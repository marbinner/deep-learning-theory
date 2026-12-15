//! Widen a network on the same task, data and Gaussian prefix. Compare
//! independent label flips and the intervention of replacing them by their
//! conditional means, either at the start or after a common training prefix.
use super::{
    Activation, Atom, D, Output, Task, VERTICES, derivatives, draw, forecast, initialization, pass, pass_ordered, products, update_layers,
};
use dlt_figures::rng::Rng;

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
            Schedule::Narrow => self.train::<8>(i, act, schedule, labels),
            _ => self.train::<32>(i, act, schedule, labels),
        }
    }

    fn train<const M: usize>(&self, i: usize, act: Activation, schedule: Schedule, labels: Labels) -> Trace {
        let (mut model, own) = initialization::<M>(self.task.seed, 0);
        let step = match schedule {
            Schedule::Narrow | Schedule::Wide => own,
            _ => initialization::<8>(self.task.seed, 0).1,
        };
        let hidden_step = if schedule == Schedule::Matched { 4. * step } else { step };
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
}
