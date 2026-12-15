//! Widen a network on the same task, data and Gaussian prefix. Compare
//! independent label flips and the intervention of replacing them by their
//! conditional means, either at the start or after a common training prefix.
use super::{
    Activation, Atom, D, Output, Task, VERTICES, derivatives, draw, forecast, initialization, pass, pass_ordered, products, update_layers,
};
use dlt_figures::rng::Rng;

pub mod transfer;

pub const HORIZON: usize = 4096;
pub const CHECKPOINTS: [usize; 5] = [256, 512, 1024, 2048, HORIZON];
const SWITCH: usize = 1024;

/// The two forecasts and two terms in the decision, before training.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prediction {
    pub narrow: usize,
    pub wide: usize,
    pub delay: f64,
    pub penalty: f64,
}
impl Prediction {
    pub fn difference(self) -> f64 {
        self.delay - self.penalty
    }
}
fn predicted<const M: usize>(sample: &[Atom], seed: u64, n: usize, act: Activation) -> usize {
    let (model, step) = initialization::<M>(seed, 0);
    let (map, third) = derivatives(&model, act, sample);
    forecast(&map, &third, step, 0.125 / (n as f64).sqrt(), HORIZON).positive
}

impl Task {
    /// Frozen Test 6 decision. The size and flip rate are known. No scoring
    /// vertices, counterfactual labels or fitted networks enter this function.
    pub fn width_prediction(&self, index: usize, act: Activation) -> Prediction {
        let sample = &self.inputs[index];
        let n = self.sizes[index];
        let narrow = predicted::<8>(sample, self.seed, n, act);
        let wide = predicted::<32>(sample, self.seed, n, act);
        let bin = |t: usize| [384, 1024, 2048].partition_point(|&edge| t >= edge);
        let cost = match act {
            Activation::Relu => [0.02, 0.10, 0.22, 0.58],
            Activation::Smooth => [0.005, 0.010, 0.020, 0.55],
        };
        let delay = cost[bin(narrow)] - [0., 0., 0.005, 0.18][bin(wide)];
        let signal = self.beta * self.beta;
        Prediction {
            narrow,
            wide,
            delay,
            penalty: 80. * (1. - signal) / (n as f64 * signal),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Schedule {
    Narrow,
    Wide,
    Common,
    Matched,
    Fast,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Labels {
    A,
    B,
    Mean,
    Switch,
}

pub struct Study {
    pub task: Task,
    second: Vec<Vec<Atom>>,
    means: Vec<Vec<Atom>>,
    // Sample label differences per vertex, divided by n. Unlike the compressed
    // training samples, these have zero entries at any unobserved vertices.
    differences: Vec<[f64; VERTICES]>,
}

impl Study {
    pub fn new(seed: u64, sizes: &[usize], beta: f64) -> Self {
        let task = Task::new(seed, sizes, beta);
        let mut second = Vec::new();
        let mut means = Vec::new();
        let mut differences = Vec::new();
        let mut flips = Rng::new(50_000 + seed);
        let (words, _) = draw(D, &products(D)[D..], *sizes.last().unwrap(), beta, seed);
        let mut sums = [0i64; VERTICES];
        let mut counts = [0u32; VERTICES];
        for (block, group) in words.chunks_exact(D + 1).enumerate() {
            for bit in 0..32 {
                let mask = group[..D]
                    .iter()
                    .enumerate()
                    .fold(0usize, |x, (j, &column)| x | ((((column >> bit) & 1) as usize) << j));
                let sign = if task.population[mask].moment > 0. { 1 } else { -1 };
                counts[mask] += 1;
                sums[mask] += if flips.uniform() < (1. + beta) / 2. { sign } else { -sign };
            }
            let n = (block + 1) * 32;
            let i = second.len();
            if n == sizes[i] {
                let mut alt = Vec::new();
                let mut exact = Vec::new();
                let mut diff = [0.; VERTICES];
                for (mask, &count) in counts.iter().enumerate() {
                    if count == 0 {
                        continue;
                    }
                    let a = task.inputs[i][alt.len()];
                    let p = task.population[mask];
                    assert_eq!(a.x, p.x);
                    assert_eq!(a.mass, count as f64 / n as f64);
                    let moment = sums[mask] as f64 / n as f64;
                    diff[mask] = a.moment - moment;
                    alt.push(Atom { moment, ..a });
                    exact.push(Atom {
                        moment: a.mass * (p.moment / p.mass),
                        ..a
                    });
                }
                second.push(alt);
                means.push(exact);
                differences.push(diff);
            }
        }
        Study {
            task,
            second,
            means,
            differences,
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Score {
    pub gain: f64,
    pub signal: f64,
    pub orthogonal: f64,
}
type Values = [f64; VERTICES];
pub struct Trace {
    pub first: usize,
    pub step: f64,
    pub hidden_step: f64,
    pub scores: [Score; CHECKPOINTS.len()],
    values: Vec<Values>,
}
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    pub signal: f64,
    pub orthogonal: f64,
    pub alignment: f64,
}

fn score(values: &Values, population: &[Atom], beta: f64) -> Score {
    let mut signal = 0.;
    let mut energy = 0.;
    for (p, &f) in population.iter().zip(values) {
        signal += f * p.moment;
        energy += f * f * p.mass;
    }
    signal /= beta * beta;
    energy /= beta * beta;
    Score {
        gain: 2. * signal - energy,
        signal,
        orthogonal: energy - signal * signal,
    }
}

impl Study {
    pub fn run(&self, i: usize, act: Activation, schedule: Schedule, labels: Labels) -> Trace {
        match schedule {
            Schedule::Narrow | Schedule::Fast => self.train::<8>(i, act, schedule, labels),
            _ => self.train::<32>(i, act, schedule, labels),
        }
    }

    fn train<const M: usize>(&self, i: usize, act: Activation, schedule: Schedule, labels: Labels) -> Trace {
        let (mut model, own) = initialization::<M>(self.task.seed, 0);
        let step = match schedule {
            Schedule::Narrow | Schedule::Wide => own,
            _ => initialization::<8>(self.task.seed, 0).1,
        };
        let hidden_step = schedule.hidden_factor() * step;
        let mut out = Output::default();
        let mut trace = Trace {
            first: HORIZON + 1,
            step,
            hidden_step,
            scores: Default::default(),
            values: Vec::with_capacity(CHECKPOINTS.len()),
        };
        let mut sample = match labels {
            Labels::A | Labels::Switch => &self.task.inputs[i],
            Labels::B => &self.second[i],
            Labels::Mean => &self.means[i],
        };
        let population = &self.task.population;
        let mut gradient = pass::<M, true>(&model, act, sample, &mut out);
        for t in 1..=HORIZON {
            update_layers(&mut model, &gradient, step, hidden_step);
            if labels == Labels::Switch && t == SWITCH {
                // The gradient at time 1024 is used for update 1025.
                sample = &self.means[i];
            }
            gradient = pass::<M, true>(&model, act, sample, &mut out);
            let checkpoint = t == CHECKPOINTS[trace.values.len()];
            if trace.first > HORIZON || checkpoint {
                if sample.len() != VERTICES {
                    pass::<M, false>(&model, act, population, &mut out);
                }
                let now = score(&out.values, population, self.task.beta);
                if trace.first > HORIZON && now.gain >= 0.1 {
                    trace.first = t;
                }
                if checkpoint {
                    trace.scores[trace.values.len()] = now;
                    trace.values.push(out.values);
                }
            }
        }
        trace
    }

    pub fn noise(&self, i: usize, checkpoint: usize, a: &Trace, b: &Trace) -> Noise {
        let mut diff = [0.; VERTICES];
        let mut alignment = 0.;
        for (j, x) in diff.iter_mut().enumerate() {
            *x = a.values[checkpoint][j] - b.values[checkpoint][j];
            alignment += *x * self.differences[i][j];
        }
        let beta = self.task.beta;
        let measures = score(&diff, &self.task.population, beta);
        Noise {
            signal: 0.5 * measures.signal.powi(2),
            orthogonal: 0.5 * measures.orthogonal,
            alignment: alignment * self.task.sizes[i] as f64 / (2. * (1. - beta * beta)),
        }
    }
}

impl Task {
    /// Evaluate every clone's gradient. Only the summation order is grouped.
    /// Return the two maximum absolute discrepancies through updates 32 and 4096.
    pub fn clone_control(&self, i: usize, act: Activation) -> [f64; 2] {
        let (mut small, step) = initialization::<8>(self.seed, 0);
        let mut large = std::array::from_fn(|j| {
            let mut u = small[j / 4];
            u.a *= 0.5;
            u
        });
        let (mut a, mut b) = (Output::default(), Output::default());
        let mut maxima = [0f64; 2];
        let train = &self.inputs[i];
        for t in 0..=HORIZON {
            let ga = pass::<8, true>(&small, act, train, &mut a);
            let gb = pass_ordered::<32, true, true>(&large, act, train, &mut b);
            if train.len() != VERTICES {
                pass::<8, false>(&small, act, &self.population, &mut a);
                pass_ordered::<32, false, true>(&large, act, &self.population, &mut b);
            }
            for (&x, &y) in a.values.iter().zip(&b.values) {
                if !x.is_finite() || !y.is_finite() {
                    maxima[1] = f64::INFINITY;
                }
                maxima[1] = maxima[1].max((x - y).abs());
            }
            if t == 32 {
                maxima[0] = maxima[1];
            }
            if t < HORIZON {
                update_layers(&mut small, &ga, step, step);
                update_layers(&mut large, &gb, step, 4. * step);
            }
        }
        maxima
    }
}

/// The first task and the two primary endpoint sizes give a small replay of
/// both the forecast error and the intervention, independent of the large CSV.
pub static EXPERIMENT: crate::Experiment = crate::Experiment {
    id: "rotated-parity-width",
    title: "Does widening improve the final prediction on one rotated triple?",
    file: file!(),
    method: "Use Test 6 task 600101, start zero, dimension eight, a random signed triple, \
    signal 1/2, and label flips A. Use the first 1024 and 65536 examples of the same sample. \
    Start width 8 and 32 ReLU networks at zero readouts and biases, sharing the Gaussian prefix. \
    Use each width's step 4/(1 + mean squared incoming coordinate) for all 4096 full-batch updates \
    on half the mean squared error. Predict the difference with the delay table and noise penalty \
    in the note. Score on all 256 vertices. Record first recovery of 10%, recovery at step 4096 \
    and energy perpendicular to the signed triple divided by signal squared. At the smaller size \
    repeat with conditional mean labels after update 1024.",
    run: example,
};

fn example() -> Vec<crate::Finding> {
    let sizes = [1024, 65536];
    let study = Study::new(600101, &sizes, 0.5);
    let mut out = Vec::new();
    let mut push = |name: String, value: f64, expected: f64, tolerance: f64| {
        out.push(crate::Finding {
            name,
            value,
            expected: crate::Expected::Near {
                value: expected,
                within: tolerance,
            },
        });
    };
    let act = Activation::Relu;
    for (i, n) in sizes.iter().enumerate() {
        let p = study.task.width_prediction(i, act);
        push(format!("Forecast time at width 8, n = {n}"), p.narrow as f64, [205., 3935.][i], 0.);
        push(format!("Forecast time at width 32, n = {n}"), p.wide as f64, [170., 192.][i], 0.);
        push(
            format!("Forecast gain difference, n = {n}"),
            p.difference(),
            [-0.214375, 0.576338][i],
            0.000001,
        );
        for (j, (m, plan)) in [(8, Schedule::Narrow), (32, Schedule::Wide)].into_iter().enumerate() {
            let trace = study.run(i, act, plan, Labels::A);
            let stop = trace.scores[CHECKPOINTS.len() - 1];
            let tag = format!("width {m}, n = {n}");
            push(
                format!("First 10% at {tag}"),
                trace.first as f64,
                [[474., 230.], [1054., 288.]][i][j],
                0.,
            );
            push(
                format!("Final recovery at {tag}"),
                stop.gain,
                [[0.767828, 0.508708], [0.989322, 0.994635]][i][j],
                0.000001,
            );
            push(
                format!("Orthogonal energy at {tag}"),
                stop.orthogonal,
                [[0.210906, 0.480115], [0.010649, 0.005363]][i][j],
                0.000001,
            );
            if i == 0 {
                let switched = study.run(i, act, plan, Labels::Switch);
                push(
                    format!("Recovery after changing labels at {tag}"),
                    switched.scores[CHECKPOINTS.len() - 1].gain,
                    [0.997715, 0.998105][j],
                    0.000001,
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_paired_and_the_decision_does_not_read_scoring_data() {
        let mut study = Study::new(240001, &[128, 1024], 0.5);
        let expected = study.task.width_prediction(0, Activation::Relu);
        assert!(study.task.inputs[0].len() < VERTICES);
        for i in 0..2 {
            let first = &study.task.inputs[i];
            assert_eq!(study.second[i].len(), first.len());
            assert!(study.differences[i].iter().any(|&x| x != 0.));
            for ((a, b), c) in first.iter().zip(&study.second[i]).zip(&study.means[i]) {
                assert_eq!(a.x, b.x);
                assert_eq!(b.x, c.x);
                assert_eq!(a.mass, b.mass);
                assert_eq!(b.mass, c.mass);
                assert_eq!(c.moment.abs(), 0.5 * c.mass);
            }
        }
        study.task.population.clear();
        assert_eq!(study.task.width_prediction(0, Activation::Relu), expected);
    }

    #[test]
    fn score_decomposes_prediction_error_on_a_complete_support() {
        let task = Task::new(240002, &[128], 0.5);
        let values = std::array::from_fn(|j| 0.7 * (j as f64).sin());
        let result = score(&values, &task.population, task.beta);
        let error = task
            .population
            .iter()
            .zip(values)
            .map(|(p, f)| p.mass * ((f - p.moment / p.mass) / task.beta).powi(2))
            .sum::<f64>();
        assert!((1. - result.gain - error).abs() < 1e-12);
        assert!(((1. - result.signal).powi(2) + result.orthogonal - error).abs() < 1e-12);
    }

    #[test]
    fn copying_four_times_preserves_all_three_parameter_blocks() {
        let task = Task::new(240003, &[128], 0.5);
        for act in [Activation::Relu, Activation::Smooth] {
            let (mut small, step) = initialization::<8>(task.seed, 0);
            for (i, unit) in small.iter_mut().enumerate() {
                unit.a = 0.0625 * (i as f64 - 3.);
                unit.b = 0.03125 * i as f64;
            }
            let mut large = std::array::from_fn(|j| {
                let mut unit = small[j / 4];
                unit.a *= 0.5;
                unit
            });
            let (mut x, mut y) = (Output::default(), Output::default());
            for _ in 0..8 {
                let ga = pass::<8, true>(&small, act, &task.inputs[0], &mut x);
                let gb = pass_ordered::<32, true, true>(&large, act, &task.inputs[0], &mut y);
                assert_eq!(x.values, y.values);
                update_layers(&mut small, &ga, step, step);
                update_layers(&mut large, &gb, step, 4. * step);
                for (i, copy) in large.iter().enumerate() {
                    let original = small[i / 4];
                    assert_eq!(copy.w, original.w);
                    assert_eq!(copy.b, original.b);
                    assert_eq!(2. * copy.a, original.a);
                }
            }
        }
    }

    #[test]
    fn linear_alignment_matches_the_uncompressed_pair_sum() {
        let (seed, n, beta) = (240004, 1024, 0.5);
        let study = Study::new(seed, &[n], beta);
        let (words, truth) = draw(D, &products(D)[D..], n, beta, seed);
        let feature = products(D)[D + truth.index];
        let mut flips = Rng::new(50_000 + seed);
        let mut direct = 0.;
        for group in words.chunks_exact(D + 1) {
            for bit in 0..32 {
                let value = |i: usize| if group[i] >> bit & 1 == 1 { -1. } else { 1. };
                let f = value(0) + 2. * value(1);
                let target = feature.iter().fold(truth.sign, |z, &index| z * value(index as usize));
                let b = if flips.uniform() < 0.75 { target } else { -target };
                direct += f * (value(D) - b);
            }
        }
        let values = std::array::from_fn(|mask| {
            let first = if mask & 1 == 1 { -1. } else { 1. };
            let second = if mask & 2 == 2 { -2. } else { 2. };
            first + second
        });
        let make = |p| Trace {
            first: 0,
            step: 0.,
            hidden_step: 0.,
            scores: Default::default(),
            values: vec![p],
        };
        let estimate = study.noise(0, 0, &make(values), &make([0.; VERTICES]));
        assert!((estimate.alignment - direct / 1.5).abs() < 1e-10);
        assert!(estimate.signal < 1e-15);
        assert!((estimate.orthogonal - 10.).abs() < 1e-12);
    }
}
