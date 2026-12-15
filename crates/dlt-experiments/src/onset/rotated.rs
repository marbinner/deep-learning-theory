//! Select an initialization using training derivatives on a hidden triple.
//! Population moments are kept for scoring and a separate oracle comparison.
use super::quadratic::{Direction, Expansion};
use crate::learnability::{
    draw, products,
    rotated::{D, Point, dot, hidden_weights, rotate, rotation},
};
use crate::{Expected, Experiment, Finding};

pub mod width;

const VERTICES: usize = 1 << D;
pub const STARTS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Activation {
    Relu,
    Smooth,
}

impl Activation {
    pub fn name(self) -> &'static str {
        match self {
            Self::Relu => "relu",
            Self::Smooth => "smooth",
        }
    }

    #[inline]
    fn evaluate(self, z: f64) -> (f64, f64) {
        match self {
            Self::Relu => (z.max(0.), if z > 0. { 1. } else { 0. }),
            Self::Smooth => {
                let r = (z * z + 0.25).sqrt();
                (0.5 * (z + r), 0.5 * (1. + z / r))
            }
        }
    }

    fn second(self, z: f64) -> f64 {
        match self {
            Self::Relu => 0.,
            Self::Smooth => 0.125 / (z * z + 0.25).sqrt().powi(3),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Atom {
    // The observed input, already divided by √d.
    x: Point,
    mass: f64,
    // Sum of labels at this vertex divided by the total sample size.
    moment: f64,
}

/// Prefixes compressed to the observed examples and an independent
/// evaluator of population risk on the complete cube.
pub struct Task {
    pub seed: u64,
    pub beta: f64,
    sizes: Vec<usize>,
    inputs: Vec<Vec<Atom>>,
    population: Vec<Atom>,
}

impl Task {
    pub fn new(seed: u64, sizes: &[usize], beta: f64) -> Self {
        assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(sizes.iter().all(|n| n.is_multiple_of(32) && *n > 0));
        let features = products(D);
        let triples = &features[D..];
        let last = *sizes.last().unwrap();
        let (words, truth) = draw(D, triples, last, beta, seed);
        let axes = rotation(seed);
        let mut population = Vec::with_capacity(VERTICES);
        for mask in 0..VERTICES {
            let signs: Point = std::array::from_fn(|i| if mask & (1 << i) == 0 { 1. } else { -1. });
            let y = triples[truth.index].iter().fold(beta * truth.sign, |v, &i| v * signs[i as usize]);
            population.push(Atom {
                x: rotate(&signs, &axes).map(|v| v / (D as f64).sqrt()),
                mass: 1. / VERTICES as f64,
                moment: y / VERTICES as f64,
            });
        }
        let mut counts = [0u32; VERTICES];
        let mut sums = [0i64; VERTICES];
        let mut inputs = Vec::new();
        for (block, group) in words.chunks_exact(D + 1).enumerate() {
            for bit in 0..32 {
                let mut mask = 0;
                for (j, &column) in group[..D].iter().enumerate() {
                    mask |= (((column >> bit) & 1) as usize) << j;
                }
                counts[mask] += 1;
                sums[mask] += if (group[D] >> bit) & 1 == 0 { 1 } else { -1 };
            }
            let n = 32 * (block + 1);
            if n == sizes[inputs.len()] {
                // Missing vertices are omitted. No population probabilities
                // or conditional means enter the sample.
                let train = (0..VERTICES)
                    .filter(|&i| counts[i] != 0)
                    .map(|i| Atom {
                        x: population[i].x,
                        mass: counts[i] as f64 / n as f64,
                        moment: sums[i] as f64 / n as f64,
                    })
                    .collect();
                inputs.push(train);
            }
        }
        Self {
            seed,
            beta,
            sizes: sizes.to_vec(),
            inputs,
            population,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Unit {
    w: Point,
    b: f64,
    a: f64,
}

impl Unit {
    #[inline]
    fn pre(&self, x: &Point) -> f64 {
        dot(&self.w, x) + self.b
    }
}

fn initialization<const M: usize>(seed: u64, start: usize) -> ([Unit; M], f64) {
    assert!(M > 0 && M <= 64 && start < STARTS);
    let mut normals = hidden_weights(seed + 100000 + 10000 * start as u64, M);
    let model = std::array::from_fn(|_| Unit {
        w: normals.next().unwrap(),
        ..Unit::default()
    });
    let variance = model.iter().map(|u| dot(&u.w, &u.w)).sum::<f64>() / (M * D) as f64;
    (model, 4. / (1. + variance))
}

// Coefficients of the third directional derivative divided by six.
// cross[i,j] multiplies a_i a_j k_j and diagonal[j] multiplies a_j k_j²,
// where the displacement in hidden block j is the mixed row times k_j.
struct Third {
    cross: Vec<f64>,
    diagonal: Vec<f64>,
}

impl Third {
    fn along(&self, z: &Direction<'_>) -> f64 {
        let a = z.readout;
        let k = z.hidden_multiplier;
        let mut v = 0.;
        for (i, row) in self.cross.chunks_exact(a.len()).enumerate() {
            let mut product = self.diagonal[i] * k[i] * k[i];
            for j in 0..a.len() {
                product += row[j] * a[j] * k[j];
            }
            v += a[i] * product;
        }
        v
    }
}

fn derivatives<const M: usize>(model: &[Unit; M], act: Activation, sample: &[Atom]) -> (Expansion, Third) {
    let scale = 1. / (M as f64).sqrt();
    let mut mixed = [Unit::default(); M];
    let mut gram = vec![0.; M * M];
    let mut force = vec![0.; M];
    for atom in sample {
        let mut f = [0.; M];
        for j in 0..M {
            let (value, slope) = act.evaluate(model[j].pre(&atom.x));
            f[j] = scale * value;
            force[j] += atom.moment * f[j];
            let d = atom.moment * scale * slope;
            mixed[j].b += d;
            for l in 0..D {
                mixed[j].w[l] += d * atom.x[l];
            }
        }
        for (v, row) in f.iter().zip(gram.chunks_exact_mut(M)) {
            for j in 0..M {
                row[j] += atom.mass * v * f[j];
            }
        }
    }
    let strength = mixed.iter().map(|u| dot(&u.w, &u.w) + u.b * u.b).collect();
    let map = Expansion {
        gram,
        force,
        strength,
        offset: vec![0.; M],
    };
    let mut cross = vec![0.; M * M];
    let mut diagonal = vec![0.; M];
    for atom in sample {
        let mut f = [0.; M];
        let mut response = [0.; M];
        for j in 0..M {
            let p = model[j].pre(&atom.x);
            let (value, slope) = act.evaluate(p);
            let arg = mixed[j].pre(&atom.x);
            f[j] = value * scale;
            response[j] = scale * slope * arg;
            diagonal[j] -= 0.5 * atom.moment * scale * act.second(p) * arg * arg;
        }
        for (v, row) in f.iter().zip(cross.chunks_exact_mut(M)) {
            for j in 0..M {
                row[j] += atom.mass * v * response[j];
            }
        }
    }
    (map, Third { cross, diagonal })
}

#[derive(Debug, Clone, Copy)]
pub struct Times {
    pub quadratic: usize,
    pub positive: usize,
    pub training: usize,
}

fn forecast(map: &Expansion, third: &Third, step: f64, r: f64, horizon: usize) -> Times {
    let mut times = [horizon + 1; 3];
    map.visit(step, horizon, |t, z| {
        let correction = -(1. + 3. / z.growth(step)) * third.along(&z);
        let positive = z.positive(correction);
        for (slot, score) in times.iter_mut().zip([z.quadratic, positive, z.training]) {
            if *slot > horizon && score >= r {
                *slot = t;
            }
        }
        !times.iter().any(|&v| v > horizon)
    });
    let [quadratic, positive, training] = times;
    Times {
        quadratic,
        positive,
        training,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Run {
    pub step: f64,
    pub force_norm: f64,
    pub margin: f64,
    pub predicted: Times,
    pub oracle: usize,
    pub small: usize,
    pub tenth: usize,
    pub gain: f64,
    pub first_change: usize,
    pub changed: f64,
}

// For a full sample support the evaluator can reuse the predictions
// computed for the gradient. Otherwise evaluate on all vertices separately.
struct Output {
    values: [f64; VERTICES],
    signs: [u64; VERTICES],
}

impl Default for Output {
    fn default() -> Self {
        Self {
            values: [0.; VERTICES],
            signs: [0; VERTICES],
        }
    }
}

fn pass<const M: usize, const TRAIN: bool>(model: &[Unit; M], act: Activation, data: &[Atom], out: &mut Output) -> [Unit; M] {
    pass_ordered::<M, TRAIN, false>(model, act, data, out)
}

// Only the fourfold clone control groups each block of four summands.
// In exact arithmetic the update is independent of the order of the sum.
fn pass_ordered<const M: usize, const TRAIN: bool, const CLONES: bool>(
    model: &[Unit; M],
    act: Activation,
    data: &[Atom],
    out: &mut Output,
) -> [Unit; M] {
    let mut gradient = [Unit::default(); M];
    let scale = 1. / (M as f64).sqrt();
    for (i, atom) in data.iter().enumerate() {
        let mut values = [0.; M];
        let mut slopes = [0.; M];
        let mut signs = 0u64;
        let mut y = 0.;
        let mut subtotal = 0.;
        for j in 0..M {
            let z = model[j].pre(&atom.x);
            signs |= u64::from(z > 0.) << j;
            (values[j], slopes[j]) = act.evaluate(z);
            if CLONES {
                subtotal += model[j].a * values[j];
                if j % 4 == 3 {
                    y += subtotal;
                    subtotal = 0.;
                }
            } else {
                y += model[j].a * values[j];
            }
        }
        y *= scale;
        out.values[i] = y;
        out.signs[i] = signs;
        if TRAIN {
            let residual = (atom.moment - atom.mass * y) * scale;
            for j in 0..M {
                gradient[j].a += residual * values[j];
                let h = residual * model[j].a * slopes[j];
                gradient[j].b += h;
                for k in 0..D {
                    gradient[j].w[k] += h * atom.x[k];
                }
            }
        }
    }
    gradient
}

fn update<const M: usize>(model: &mut [Unit; M], gradient: &[Unit; M], step: f64) {
    update_layers(model, gradient, step, step);
}

fn update_layers<const M: usize>(model: &mut [Unit; M], gradient: &[Unit; M], readout: f64, step: f64) {
    for (u, v) in model.iter_mut().zip(gradient) {
        u.a += readout * v.a;
        u.b += step * v.b;
        for k in 0..D {
            u.w[k] += step * v.w[k];
        }
    }
}

impl Task {
    /// Only the compressed training sample enters this selection.
    pub fn select<const M: usize>(&self, index: usize, act: Activation, horizon: usize) -> usize {
        (0..STARTS)
            .min_by_key(|&i| {
                let (model, step) = initialization::<M>(self.seed, i);
                let (map, third) = derivatives(&model, act, &self.inputs[index]);
                forecast(&map, &third, step, 0.125 / (self.sizes[index] as f64).sqrt(), horizon).positive
            })
            .unwrap()
    }

    /// Replay a fixed budget without scoring. Return the full parameter
    /// values so a timing experiment can consume the actual work.
    pub fn fit<const M: usize>(&self, index: usize, start: usize, act: Activation, steps: usize) -> [(Point, f64, f64); M] {
        let (mut model, step) = initialization::<M>(self.seed, start);
        let mut out = Output::default();
        for _ in 0..steps {
            let gradient = pass::<M, true>(&model, act, &self.inputs[index], &mut out);
            update(&mut model, &gradient, step);
        }
        model.map(|u| (u.w, u.b, u.a))
    }

    fn train<const M: usize>(&self, mut model: [Unit; M], act: Activation, index: usize, horizon: usize, run: &mut Run, early: bool) {
        let sample = &self.inputs[index];
        let population = &self.population;
        let step = run.step;
        let beta = self.beta;
        let mut out = Output::default();
        let mut gradient = pass::<M, true>(&model, act, sample, &mut out);
        if sample.len() < VERTICES {
            pass::<M, false>(&model, act, population, &mut out);
        }
        let initial = out.signs;
        let r = 0.125 / (self.sizes[index] as f64).sqrt();
        for t in 1..=horizon {
            update(&mut model, &gradient, step);
            gradient = pass::<M, true>(&model, act, sample, &mut out);
            if sample.len() < VERTICES {
                pass::<M, false>(&model, act, population, &mut out);
            }
            let drop = population
                .iter()
                .zip(&out.values)
                .map(|(p, &f)| f * (p.moment - 0.5 * p.mass * f))
                .sum::<f64>();
            assert!(drop.is_finite());
            run.gain = 2. * drop / (beta * beta);
            if run.tenth > horizon && run.gain >= 0.1 {
                run.tenth = t;
            }
            if run.first_change > horizon && out.signs != initial {
                run.first_change = t;
            }
            if run.small > horizon && (drop >= r || t == horizon) {
                if drop >= r {
                    run.small = t;
                }
                let flips = out.signs.iter().zip(initial.iter()).map(|(a, b)| (a ^ b).count_ones()).sum::<u32>();
                run.changed = flips as f64 / (M * VERTICES) as f64;
            }
            if early && run.small <= horizon && run.tenth <= horizon {
                break;
            }
        }
    }

    pub fn run<const M: usize>(&self, index: usize, start: usize, act: Activation, horizon: usize) -> Run {
        self.trial::<M>(index, start, act, horizon, false)
    }
    fn trial<const M: usize>(&self, index: usize, start: usize, act: Activation, horizon: usize, early: bool) -> Run {
        let sample = &self.inputs[index];
        let (model, step) = initialization::<M>(self.seed, start);
        let margin = sample
            .iter()
            .flat_map(|p| model.iter().map(move |u| u.pre(&p.x).abs()))
            .fold(f64::INFINITY, f64::min);
        let r = 0.125 / (self.sizes[index] as f64).sqrt();
        let (map, third) = derivatives(&model, act, sample);
        let force_norm = map.force.iter().map(|v| v * v).sum::<f64>().sqrt();
        let predicted = forecast(&map, &third, step, r, horizon);
        let (mut oracle_map, _) = derivatives(&model, act, &self.population);
        oracle_map.force = map.force;
        let oracle = oracle_map.predict(step, [r], horizon)[0].unanchored;
        let mut run = Run {
            step,
            force_norm,
            margin,
            predicted,
            oracle,
            small: horizon + 1,
            tenth: horizon + 1,
            gain: 0.,
            first_change: horizon + 1,
            changed: 0.,
        };
        self.train(model, act, index, horizon, &mut run, early);
        run
    }
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "rotated-parity-selection",
    title: "Which of four zero-output networks reaches a population gain first?",
    file: file!(),
    method: "For task seeds 240101 through 240104, draw a signed triple among eight independent \
        uniform signs, 262144 examples, label flip probability 1/4 and an orthogonal rotation. \
        Seeds offset by 10000, 20000, 30000, 40000 choose the task, bit-packed inputs, flips and \
        twice orthogonalized Gaussian axes as in the hidden-feature experiment. Use width eight, \
        ReLU and (z + √(z² + 1/4))/2. Each of four starts has zero readout and biases and normal \
        incoming weights at offsets 100000, 110000, 120000, 130000. Divide inner products and \
        output sums by √8. Train all parameters by full-batch gradient descent on half mean squared \
        error at step 4 divided by one plus the mean squared incoming weight coordinate at the start. \
        Predict the first population drop of 1/(8√n) from the initial training derivatives using \
        the positive continuation. Choose the earliest predicted start, breaking ties by index. \
        Also choose by largest initial gradient norm. Score over all 256 vertices against the \
        conditional mean label. Record first crossings of the small drop and 10% of predictable \
        loss, stopping at both crossings or 4096 updates. Use 4097 for a miss. Sum capped times, \
        count misses, preactivation sign changes before the small time and fastest selected starts.",
    run: measurements,
};

fn measurements() -> Vec<Finding> {
    let mut totals = [[0usize; 10]; 2];
    const LIMIT: usize = 4096;
    for seed in 240101..=240104 {
        let task = Task::new(seed, &[262144], 0.5);
        for (row, act) in totals.iter_mut().zip([Activation::Relu, Activation::Smooth]) {
            let runs: [Run; STARTS] = std::array::from_fn(|i| task.trial::<8>(0, i, act, LIMIT, true));
            let pick = runs.iter().min_by_key(|r| r.predicted.positive).unwrap();
            let largest = runs.iter().min_by(|l, r| r.force_norm.total_cmp(&l.force_norm)).unwrap();
            let prediction = pick.predicted.positive;
            row[0] += runs.iter().map(|v| v.tenth).sum::<usize>();
            row[1] += pick.tenth;
            row[2] += largest.tenth;
            row[3] += pick.small;
            row[4] += usize::from(pick.small <= LIMIT && runs.iter().all(|r| r.small >= pick.small));
            row[5] += usize::from(pick.tenth <= LIMIT && runs.iter().all(|r| r.tenth >= pick.tenth));
            row[6] += usize::from(
                pick.small <= LIMIT && prediction <= LIMIT && 4 * prediction <= 5 * pick.small && 4 * pick.small <= 5 * prediction,
            );
            row[7] += runs.iter().filter(|r| r.tenth > LIMIT).count();
            row[8] += runs.iter().filter(|r| r.small > LIMIT).count();
            row[9] += runs.iter().filter(|r| r.first_change < r.small).count();
        }
    }
    let expected = [
        [22999, 2912, 3767, 1860, 4, 3, 4, 0, 0, 16],
        [35553, 5619, 8084, 4453, 3, 3, 3, 4, 4, 16],
    ];
    let labels = [
        "sum of 10% times for all starts",
        "sum of 10% times for selected starts",
        "sum of 10% times for largest-gradient starts",
        "sum of small times for selected starts",
        "selected start fastest at small level",
        "selected start fastest at 10%",
        "selected start within a factor 1.25 at small level",
        "misses at 10% over all starts",
        "misses at small level over all starts",
        "sign changes before capped small time over all starts",
    ];
    let mut out = Vec::new();
    for ((name, row), target) in ["ReLU", "smooth"].into_iter().zip(totals).zip(expected) {
        for ((label, value), goal) in labels.iter().zip(row).zip(target) {
            out.push(Finding {
                name: format!("{name}, {label}"),
                value: value as f64,
                expected: Expected::Near {
                    value: goal as f64,
                    within: 0.,
                },
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loss<const M: usize>(model: &[Unit; M], act: Activation, atoms: &[Atom]) -> f64 {
        let mut out = Output::default();
        pass::<M, false>(model, act, atoms, &mut out);
        atoms
            .iter()
            .zip(&out.values)
            .map(|(a, &y)| 0.5 * a.mass * (1. + y * y) - a.moment * y)
            .sum()
    }

    #[test]
    fn encoded_training_is_independent_of_the_scoring_labels() {
        // Few observations also exercise the separate evaluation pass.
        let mut task = Task::new(1234, &[64], 0.5);
        assert!(task.inputs[0].len() < VERTICES);
        let act = Activation::Smooth;
        let first = task.run::<8>(0, 0, act, 128);
        for p in &mut task.population {
            p.moment = 0.;
        }
        let other = task.run::<8>(0, 0, act, 128);
        assert_eq!(first.predicted.positive, other.predicted.positive);
        assert_eq!(first.predicted.quadratic, other.predicted.quadratic);
        assert_eq!(first.predicted.training, other.predicted.training);
        assert_ne!(first.gain, other.gain);
        assert!(other.gain <= 0.);
        assert_eq!(other.small, 129);
    }

    #[test]
    fn nested_input_counts_and_moments_match_a_separate_draw() {
        let task = Task::new(2817, &[256, 1024], 0.5);
        let small = Task::new(2817, &[256], 0.5);
        assert_eq!(task.inputs[0].len(), small.inputs[0].len());
        for (a, b) in task.inputs[0].iter().zip(&small.inputs[0]) {
            assert_eq!(a.x, b.x);
            assert_eq!(a.mass, b.mass);
            assert_eq!(a.moment, b.moment);
        }
        for sample in &task.inputs {
            assert_eq!(sample.iter().map(|p| p.mass).sum::<f64>(), 1.);
            assert!(sample.iter().all(|p| p.mass >= p.moment.abs()));
        }
        for p in &task.population {
            assert!((dot(&p.x, &p.x) - 1.).abs() < 1e-12);
        }
    }

    #[test]
    fn both_activations_have_zero_population_force_but_a_nonzero_sample_force() {
        let task = Task::new(412, &[1024], 0.5);
        let (model, _) = initialization::<8>(412, 3);
        for act in [Activation::Relu, Activation::Smooth] {
            let (population, _) = derivatives(&model, act, &task.population);
            assert!(population.force.iter().all(|v| v.abs() < 1e-14));
            assert!(population.strength.iter().any(|v| *v > 1e-10));
            let (sample, _) = derivatives(&model, act, &task.inputs[0]);
            let mut out = Output::default();
            let gradient = pass::<8, true>(&model, act, &task.inputs[0], &mut out);
            assert!(sample.force.iter().any(|v| v.abs() > 1e-6));
            for (v, u) in sample.force.iter().zip(&gradient) {
                assert!((v - u.a).abs() < 1e-14);
                assert_eq!(u.b, 0.);
                assert_eq!(u.w, [0.; D]);
            }
        }
    }

    #[test]
    fn smooth_third_derivative_and_quadratic_terms_match_the_uncompressed_loss() {
        const M: usize = 8;
        let task = Task::new(789, &[4096], 0.5);
        let sample = &task.inputs[0];
        let (model, _) = initialization::<M>(789, 0);
        let act = Activation::Smooth;
        let (map, third) = derivatives(&model, act, sample);
        // Recover each mixed vector independently by differentiating
        // the hidden force with respect to its readout at zero.
        let h = 1e-4;
        let mut out = Output::default();
        let plus = pass::<M, true>(
            &model.map(|mut u| {
                u.a = h;
                u
            }),
            act,
            sample,
            &mut out,
        );
        let minus = pass::<M, true>(
            &model.map(|mut u| {
                u.a = -h;
                u
            }),
            act,
            sample,
            &mut out,
        );
        let mut direction = [Unit::default(); M];
        let a = [0.3, -1., 0.1, 0.4, 0.95, -0.2, 0.45, 1.];
        let k = [-5., 10., 17., -7., 13., 8., -3., 11.];
        let z = Direction {
            readout: &a,
            hidden_multiplier: &k,
            squared_norm: 0.,
            quadratic: 0.,
            anchored: 0.,
            training: 0.,
        };
        let mut predicted = 0.;
        for j in 0..M {
            let diff = |l: f64, r: f64| (l - r) * k[j] / (2. * h);
            direction[j].a = a[j];
            direction[j].b = diff(plus[j].b, minus[j].b);
            for l in 0..D {
                direction[j].w[l] = diff(plus[j].w[l], minus[j].w[l]);
            }
            let actual = dot(&direction[j].w, &direction[j].w) + direction[j].b.powi(2);
            assert!((actual - map.strength[j] * k[j] * k[j]).abs() < 1e-12);
            predicted -= a[j] * map.strength[j] * k[j];
            for l in 0..M {
                predicted += 0.5 * a[j] * map.gram[j * M + l] * a[l];
            }
        }
        let f = |t: f64| {
            let mut shifted = model;
            for (u, v) in shifted.iter_mut().zip(direction) {
                u.a += t * v.a;
                u.b += t * v.b;
                for j in 0..D {
                    u.w[j] += t * v.w[j];
                }
            }
            loss(&shifted, act, sample)
        };
        let quad = |s: f64| (f(s) + f(-s) - 2. * f(0.)) / (2. * s * s);
        let cubic = |s: f64| (f(2. * s) - 2. * f(s) + 2. * f(-s) - f(-2. * s)) / (12. * s * s * s);
        let extrapolate = |g: &dyn Fn(f64) -> f64| (4. * g(0.01) - g(0.02)) / 3.;
        assert!((extrapolate(&quad) - predicted).abs() < 1e-8);
        assert!(third.along(&z).abs() > 1e-8);
        assert!((extrapolate(&cubic) - third.along(&z)).abs() < 1e-8);
    }
}
