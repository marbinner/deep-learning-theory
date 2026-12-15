//! Select an initialization using training derivatives on a hidden triple.
//! Population moments are kept for scoring and a separate oracle comparison.
use super::quadratic::{Direction, Expansion};
use crate::learnability::{
    draw, products,
    rotated::{D, Point, dot, hidden_weights, rotate, rotation},
};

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
    let mut gradient = [Unit::default(); M];
    let scale = 1. / (M as f64).sqrt();
    for (i, atom) in data.iter().enumerate() {
        let mut values = [0.; M];
        let mut slopes = [0.; M];
        let mut signs = 0u64;
        let mut y = 0.;
        for j in 0..M {
            let z = model[j].pre(&atom.x);
            signs |= u64::from(z > 0.) << j;
            (values[j], slopes[j]) = act.evaluate(z);
            y += model[j].a * values[j];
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

impl Task {
    fn train<const M: usize>(&self, mut model: [Unit; M], act: Activation, index: usize, horizon: usize, run: &mut Run) {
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
            for (u, v) in model.iter_mut().zip(&gradient) {
                u.a += step * v.a;
                u.b += step * v.b;
                for k in 0..D {
                    u.w[k] += step * v.w[k];
                }
            }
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
        }
    }

    pub fn run<const M: usize>(&self, index: usize, start: usize, act: Activation, horizon: usize) -> Run {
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
        self.train(model, act, index, horizon, &mut run);
        run
    }
}
