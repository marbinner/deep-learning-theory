//! Test an emerging feature by deleting it at its first prediction crossing.
//! The forecaster receives only a training sample, a start and solver settings.
//! The evaluation code has the data law and the independent test set.
use super::{Activation, Event, Input, Sample, THRESHOLD, Unit, project, start};
use dlt_figures::rng::Rng;

pub mod selection;

const TEST_SIZE: usize = 16_384;
const CUBIC: Activation = Activation::Cubic;

#[derive(Clone, Copy, Debug)]
enum Law {
    Axis(f64),
    Rotated(f64),
    Oblique,
    Linear,
}
fn rotate([a, b, c]: Input) -> Input {
    let r = std::f64::consts::FRAC_1_SQRT_2;
    [(a + b) * r, (a - b) * r, c]
}
fn parity([a, b, c]: Input) -> f64 {
    (a * b * c).signum()
}

impl Law {
    fn named(case: &str) -> Self {
        match case {
            "random" => Self::Axis(0.),
            "noisy" => Self::Axis(0.5),
            "parity" => Self::Axis(1.),
            "rotated" => Self::Rotated(1.),
            "weak" => Self::Rotated(0.25),
            "oblique" => Self::Oblique,
            "linear" => Self::Linear,
            _ => panic!("expected random, noisy, parity, rotated, weak, oblique or linear"),
        }
    }
    fn draw(self, n: usize, seed: u64) -> Sample {
        let mut inputs = Rng::new(10_000 + seed);
        let mut signs = Rng::new(20_000 + seed);
        let mut x = Vec::with_capacity(n);
        let mut y = Vec::with_capacity(n);
        for _ in 0..n {
            let mut v = [0.; 3];
            inputs.sphere(&mut v, 1.);
            x.push(v);
            y.push(match self {
                Self::Axis(b) | Self::Rotated(b) => {
                    let feature = parity(if matches!(self, Self::Axis(_)) { v } else { rotate(v) });
                    if signs.uniform() < (1. + b) / 2. { feature } else { -feature }
                }
                Self::Linear => {
                    let sign = (v[0] - 2. * v[1] + 3. * v[2]).signum();
                    if signs.uniform() < 0.625 { sign } else { -sign }
                }
                Self::Oblique => {
                    let [a, b, c] = v;
                    ((2. * a * b + a * a - b * b) * c).signum()
                }
            });
        }
        Sample { x, y }
    }

    fn target(self, h: Unit) -> f64 {
        match self {
            Self::Axis(b) => b * axis_moment(h),
            Self::Linear => {
                // On the two-sphere the coordinate along the teacher is uniform
                // on [-1,1]. The independent label sign has mean one quarter.
                let t = (h[1] - 2. * h[2] + 3. * h[3]) / 14_f64.sqrt();
                h[0] * t * (3. * dot(h, h) - t * t) / 32.
            }
            Self::Rotated(b) => b * rotated_moment(h),
            Self::Oblique => (axis_moment(h) + rotated_moment(h)) * std::f64::consts::FRAC_1_SQRT_2,
        }
    }
}

fn axis_moment([a, u, v, w]: Unit) -> f64 {
    3. * a * u * v * w / (2. * std::f64::consts::PI)
}
fn rotated_moment(h: Unit) -> f64 {
    let [x, y, z] = rotate([h[1], h[2], h[3]]);
    axis_moment([h[0], x, y, z])
}

// Estimate both quadratures of the second angular harmonic. This uses
// the third axis and the training data but has no access to the angle.
fn planar_moments(train: &Sample) -> [f64; 2] {
    let mut sums = [0.; 2];
    for (&[a, b, c], &y) in train.x.iter().zip(&train.y) {
        let r2 = a * a + b * b;
        if r2 > 0. {
            let t = y * c.signum() / r2;
            sums[0] += t * 2. * a * b;
            sums[1] += t * (a * a - b * b);
        }
    }
    sums.map(|s| std::f64::consts::FRAC_PI_2 * s / train.x.len() as f64)
}
fn dot(x: Unit, y: Unit) -> f64 {
    x[1] * y[1] + x[2] * y[2] + x[3] * y[3]
}
fn inner(x: Unit, y: Unit) -> f64 {
    let d = dot(x, y);
    x[0] * y[0] * d * (2. * d * d + 3. * dot(x, x) * dot(y, y)) / 35.
}

fn contribution(q: Unit, x: Input) -> f64 {
    q[0] * project(q, x).powi(3)
}

// h is the candidate and g is the sum of the background neurons. The
// population gain is E[y h] minus E[g h + h²/2].
#[derive(Clone, Copy)]
struct Contrast {
    h: Unit,
    cost: f64,
}
impl Contrast {
    fn new(h: Unit, background: &[Unit]) -> Self {
        let cost = inner(h, h) / 2. + background.iter().map(|&q| inner(h, q)).sum::<f64>();
        Self { h, cost }
    }
    fn estimate(self, beta: f64) -> f64 {
        beta * axis_moment(self.h) - self.cost
    }
    fn exact(self, law: Law) -> f64 {
        law.target(self.h) - self.cost
    }
    fn planar(self, moments: [f64; 2]) -> f64 {
        moments[0] * axis_moment(self.h) + moments[1] * rotated_moment(self.h) - self.cost
    }
    fn planar_interval(self, estimate: f64, n: usize) -> [f64; 2] {
        let radius = std::f64::consts::FRAC_PI_2 * (2. * 80_f64.ln() / n as f64).sqrt();
        let error = radius * (axis_moment(self.h).abs() + rotated_moment(self.h).abs());
        [estimate - error, estimate + error]
    }
    fn interval(self, beta: f64, n: usize) -> [f64; 2] {
        let radius = (2. * 40_f64.ln() / n as f64).sqrt();
        let a = self.estimate((beta - radius).max(-1.));
        let b = self.estimate((beta + radius).min(1.));
        [a.min(b), a.max(b)]
    }
}

fn mean_gain(sample: &Sample, h: Unit, background: &[Unit]) -> f64 {
    sample
        .x
        .iter()
        .zip(&sample.y)
        .map(|(&x, y)| {
            let g = background.iter().map(|&q| contribution(q, x)).sum::<f64>();
            let feature = contribution(h, x);
            feature * (y - g - feature / 2.)
        })
        .sum::<f64>()
        / sample.x.len() as f64
}
fn label_moment(sample: &Sample) -> f64 {
    sample.x.iter().zip(&sample.y).map(|(&x, y)| parity(x) * y).sum::<f64>() / sample.x.len() as f64
}

#[derive(Clone, Copy)]
struct Proxy {
    neuron: usize,
    contrast: Contrast,
    training: f64,
}
impl Proxy {
    fn new(train: &Sample, event: Event, background: &[Unit]) -> Self {
        let mut h = event.q;
        // Choose the predicted sign and RMS without looking at the observed
        // checkpoint. Rescaling only the output preserves the cubic profile.
        h[0] *= THRESHOLD / train.power(h, CUBIC).sqrt();
        Self {
            neuron: event.neuron,
            contrast: Contrast::new(h, background),
            training: mean_gain(train, h, background),
        }
    }
}
fn forecast(train: &Sample, units: &[Unit], scale: f64, fine: bool) -> [Option<Proxy>; 2] {
    let p = train.predict(units, CUBIC, scale, fine);
    [
        p.first.map(|e| Proxy::new(train, e, &[])),
        p.retained.zip(p.isolated).map(|(e, g)| Proxy::new(train, e, &[g])),
    ]
}

/// Scores available before training. The oracle is an evaluation diagnostic
/// computed with the true label law, never an input to the prediction.
#[derive(Clone, Copy, Debug)]
pub struct Forecast {
    pub neuron: usize,
    pub estimate: f64,
    pub training: f64,
    pub zero: f64,
    pub oracle: f64,
    pub planar: f64,
}
/// The full coupled network evaluated with and without one neuron, with no refit.
#[derive(Clone, Copy, Debug)]
pub struct Measured {
    pub neuron: usize,
    pub time: f64,
    pub exact: f64,
    pub test: f64,
    pub training: f64,
    pub estimated: f64,
    pub bounds: [f64; 2],
    pub planar: f64,
    pub planar_bounds: [f64; 2],
}
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub beta: f64,
    pub moments: [f64; 2],
    pub predicted: Option<Forecast>,
    pub shadow: Option<f64>,
    pub measured: Option<Measured>,
}

pub fn run_pair(case: &str, n: usize, seed: u64, scale: f64, step: f64) -> [Row; 2] {
    assert!(n > 0 && scale > 0. && step > 0.);
    let law = Law::named(case);
    let train = law.draw(n, seed);
    let units = start(seed);
    let beta = label_moment(&train);
    let moments = planar_moments(&train);
    let main = forecast(&train, &units, scale, step < 0.5);
    let shadow = forecast(&train, &start(40_000 + seed), scale, step < 0.5);
    let mut rows = std::array::from_fn(|k| Row {
        beta,
        moments,
        predicted: main[k].map(|p| Forecast {
            neuron: p.neuron,
            estimate: p.contrast.estimate(beta),
            training: p.training,
            zero: p.contrast.estimate(0.),
            oracle: p.contrast.exact(law),
            planar: p.contrast.planar(moments),
        }),
        shadow: shadow[k].map(|p| p.contrast.estimate(beta)),
        measured: None,
    });

    let test = law.draw(TEST_SIZE, 40_000 + seed);
    let mut k = 0;
    train.train_with_crossings(&units, CUBIC, scale, step, 2, |e, state| {
        let mut background = state.to_vec();
        let h = background.swap_remove(e.neuron);
        let c = Contrast::new(h, &background);
        rows[k].measured = Some(Measured {
            neuron: e.neuron,
            time: e.time,
            exact: c.exact(law),
            test: mean_gain(&test, h, &background),
            training: mean_gain(&train, h, &background),
            estimated: c.estimate(beta),
            bounds: c.interval(beta, n),
            planar: c.planar(moments),
            planar_bounds: c.planar_interval(c.planar(moments), n),
        });
        k += 1;
    });
    rows
}

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-test-effect",
    title: "Do the first two growing neurons help on new labels?",
    file: file!(),
    method: "Use seeds 8401–8432, eight standard Gaussian four-vectors per seed (output first), scale 0.04. Draw 64 normalized Gaussian triples at seed + 10000 and independently flip the sign of (x₁² − x₂²)x₃ when a uniform at seed + 20000 is at least 0.625. Use the cubic network and the original-weights isolated fit of neuron-finite-samples, step factors 0.6 for training, 0.04 for growth and 0.4 for the fit. Stop at scaled time 6 or the second distinct training RMS crossing of 0.05. Normalize predicted cubic features to RMS 0.05 with zero then isolated background. Compare the signs of their estimated loss gains with the analytic population gains at the actual crossings, without filtering by identity. Use the two training harmonics of azimuth, axis parity alone, zero correlation or empirical gain, as specified in the method. Check the actual checkpoint interval with coordinate radius (π/2)√(2 log(80)/64). Cross-check signs on 16384 fresh examples using the two data seeds increased by 40000.",
    run: experiment,
};

fn experiment() -> Vec<Finding> {
    let mut counts = [0; 13];
    for seed in 8401..=8432 {
        for row in run_pair("weak", 64, seed, 0.04, 0.6) {
            counts[0] += usize::from(row.predicted.is_none());
            counts[1] += usize::from(row.measured.is_none());
            let (Some(p), Some(m)) = (row.predicted, row.measured) else {
                continue;
            };
            let helpful = m.exact > 0.;
            let correct = |value: f64| (value > 0.) == helpful;
            let certified = m.planar_bounds[0] > 0. || m.planar_bounds[1] < 0.;
            for (count, found) in counts[2..].iter_mut().zip([
                true,
                helpful,
                correct(p.planar),
                !helpful && correct(p.planar),
                correct(p.estimate),
                correct(p.training),
                correct(p.zero),
                correct(m.test),
                certified,
                certified && !correct(m.planar),
                !helpful && m.training > 0.,
            ]) {
                *count += usize::from(found);
            }
        }
    }
    [
        ("Missing forecasts", 2),
        ("Missing observed crossings", 2),
        ("Paired crossings", 62),
        ("Helpful neurons among pairs", 36),
        ("Two moments, correct signs", 49),
        ("Two moments, harmful neurons correctly identified", 17),
        ("Axis parity alone, correct signs", 42),
        ("Empirical forecast gain, correct signs", 36),
        ("Zero label correlation, correct signs", 43),
        ("Independent test set, correct signs", 57),
        ("Checkpoint intervals excluding zero", 8),
        ("Incorrect signs among those intervals", 0),
        ("Improves training loss and harms population loss", 26),
    ]
    .into_iter()
    .zip(counts)
    .map(|((name, expected), value)| Finding {
        name: name.to_string(),
        value: value as f64,
        expected: Expected::Near {
            value: expected as f64,
            within: 0.,
        },
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_loss_difference_includes_the_background() {
        let data = Law::Rotated(0.25).draw(37, 12);
        let h = [0.7, 0.2, 0.3, -0.4];
        let g = [[-1., 0.2, -0.3, 0.1], [0.4, 0.5, 0.1, 0.8]];
        let loss = |model: &[Unit]| data.residual(model, CUBIC).iter().map(|v| v * v).sum::<f64>() / 74.;
        assert!((loss(&g) - loss(&[g[0], g[1], h]) - mean_gain(&data, h, &g)).abs() < 1e-14);
        assert!((inner(h, h) - h[0].powi(2) * dot(h, h).powi(3) / 7.).abs() < 1e-14);
        assert_eq!(inner(h, [1., 0.3, -0.2, 0.]), 0.);
    }

    #[test]
    fn moments_match_independent_labelled_averages() {
        let h = [1., 0.4, -0.7, 0.6];
        let g = [[-0.9, 0.2, 0.1, 0.8]];
        let c = Contrast::new(h, &g);
        for law in [Law::Axis(-0.5), Law::Rotated(0.25), Law::Oblique] {
            let data = law.draw(100_000, 121);
            assert!((mean_gain(&data, h, &g) - c.exact(law)).abs() < 0.004);
            assert!((c.planar(planar_moments(&data)) - c.exact(law)).abs() < 0.003);
        }
    }

    #[test]
    fn intervals_reverse_with_the_feature_sign_and_clip_at_one() {
        let c = Contrast::new([-1., 1., 1., 1.], &[]);
        let [low, high] = c.interval(1., 64);
        assert_eq!(low, c.estimate(1.));
        assert!(low < high);
        let z = Contrast::new([1., 0., 0., 1.], &[]);
        assert_eq!(z.interval(0., 64), [z.estimate(0.); 2]);
        assert_eq!(z.planar_interval(-z.cost, 64), [-z.cost; 2]);
    }

    #[test]
    fn observation_is_the_full_network_at_each_crossing() {
        let train = Law::Rotated(0.25).draw(64, 8401);
        let mut seen = Vec::new();
        train.train_with_crossings(&start(8401), CUBIC, 0.04, 0.6, 2, |event, state| {
            assert_eq!(event.q, state[event.neuron]);
            assert!((train.power(event.q, CUBIC).sqrt() - THRESHOLD).abs() < 1e-8);
            assert!(!seen.contains(&event.neuron));
            seen.push(event.neuron);
        });
        assert_eq!(seen.len(), 2);
    }
}
