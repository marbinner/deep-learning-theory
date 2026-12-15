//! A noisy three-bit parity. The local forecast uses the exact population
//! Hessian and the initial gradient of the realized sample. Training uses
//! the sample only, with no projection, weight tying or change of optimizer.
use crate::{Expected, Experiment, Finding};
use dlt_figures::rng::Rng;

pub mod bias;
pub mod cubic;
pub mod data;
pub mod quadratic;
pub mod rotated;

pub const LIMIT: usize = 120;
pub const MISSED: usize = LIMIT + 1;
pub const RATE: f64 = 4.;
pub const SIGNAL: f64 = 0.5;
const SCALE: f64 = 0.5773502691896258; // 1 / sqrt(3)

const fn signs(mask: usize) -> [f64; 3] {
    let sign = [1., -1.];
    [sign[mask & 1], sign[(mask >> 1) & 1], sign[(mask >> 2) & 1]]
}

fn parity(mask: usize) -> f64 {
    if mask.count_ones().is_multiple_of(2) { 1. } else { -1. }
}

/// Sufficient statistics on the eight vertices. The second array holds
/// sums of signed labels divided by the total number of examples.
#[derive(Clone)]
pub struct Sample {
    pub mass: [f64; 8],
    pub moment: [f64; 8],
}

impl Sample {
    pub fn population() -> Self {
        Self {
            mass: [1. / 8.; 8],
            moment: std::array::from_fn(|i| SIGNAL * parity(i) / 8.),
        }
    }

    /// One stream per seed, shared prefixes across sample sizes.
    pub fn prefixes(seed: u64, sizes: &[usize], mut inspect: impl FnMut(usize, &Self)) {
        let mut rng = Rng::new(seed);
        let mut seen = 0;
        let mut count = [0u64; 8];
        let mut sum = [0i64; 8];
        for &n in sizes {
            assert!(n > seen);
            for _ in seen..n {
                let mask = (8. * rng.uniform()) as usize;
                count[mask] += 1;
                sum[mask] += if rng.uniform() < 0.25 { -1 } else { 1 };
            }
            seen = n;
            inspect(
                n,
                &Self {
                    mass: count.map(|v| v as f64 / n as f64),
                    moment: std::array::from_fn(|i| parity(i) * sum[i] as f64 / n as f64),
                },
            );
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Unit {
    pub w: [f64; 3],
    pub a: f64,
    pub b: f64,
}

pub type Model = [Unit; 4];

pub fn start() -> Model {
    [0, 3, 5, 6].map(|i| Unit { w: signs(i), a: 0., b: 0. })
}

fn linear(u: &Unit, x: [f64; 3]) -> f64 {
    (u.w[0] * x[0] + u.w[1] * x[1] + u.w[2] * x[2]) * SCALE + u.b
}

pub fn predict(model: &Model, i: usize) -> f64 {
    let x = signs(i);
    model.iter().map(|u| u.a * linear(u, x).max(0.)).sum::<f64>() * 0.5
}

/// The negative gradient of the unregularized half mean squared error.
pub fn force(model: &Model, sample: &Sample) -> Model {
    let mut out = [Unit::default(); 4];
    for i in 0..8 {
        let x = signs(i);
        let z = model.map(|u| linear(&u, x));
        let prediction = model.iter().zip(z).map(|(u, v)| u.a * v.max(0.)).sum::<f64>() * 0.5;
        let residual = (sample.moment[i] - sample.mass[i] * prediction) * 0.5;
        for ((v, u), h) in out.iter_mut().zip(model).zip(z) {
            if h > 0. {
                v.a += residual * h;
                let db = residual * u.a;
                v.b += db;
                for (dw, s) in v.w.iter_mut().zip(x) {
                    *dw += db * SCALE * s;
                }
            }
        }
    }
    out
}

pub fn step(model: &mut Model, sample: &Sample) {
    let negative_gradient = force(model, sample);
    for (u, v) in model.iter_mut().zip(negative_gradient) {
        u.a += RATE * v.a;
        u.b += RATE * v.b;
        for (w, dw) in u.w.iter_mut().zip(v.w) {
            *w += RATE * dw;
        }
    }
}

pub fn gain(model: &Model) -> f64 {
    (0..8)
        .map(|i| {
            let z = predict(model, i) / SIGNAL;
            z * (2. * parity(i) - z)
        })
        .sum::<f64>()
        / 8.
}

// Negative Hessian on one unit-index direction. The constant vector and
// its orthogonal complement diagonalize the readout Gram matrix together.
// Diagonal (9+3)/96, off-diagonal 2/96, hence the two eigenvalues below.
pub const COMMON: f64 = 3. / 16.;
pub const CONTRAST: f64 = 5. / 48.;
pub const MIXED: f64 = -SIGNAL / 8.;

pub fn instability(gram: f64) -> f64 {
    (gram.hypot(2. * MIXED) - gram) / 2.
}

pub fn contrast(v: [f64; 4]) -> [f64; 4] {
    let mean = v.iter().sum::<f64>() / 4.;
    v.map(|x| x - mean)
}

pub fn norm2(v: [f64; 4]) -> f64 {
    v.iter().map(|x| x * x).sum()
}

pub fn forecast(projected_force2: f64, kappa: f64, t: usize) -> f64 {
    let growth = 1. + RATE * kappa;
    growth.powi(2 * t as i32) * projected_force2 / (kappa * SIGNAL.powi(2))
}

#[derive(Clone, Copy)]
pub struct Record {
    pub level: f64,
    pub observed: usize,
    pub projected: usize,
    pub expected: usize,
    pub affine: usize,
}

impl Record {
    fn new(level: f64) -> Self {
        Self {
            level,
            observed: MISSED,
            projected: MISSED,
            expected: MISSED,
            affine: MISSED,
        }
    }
    fn update(&mut self, t: usize, values: [f64; 4]) {
        for (slot, y) in [&mut self.observed, &mut self.projected, &mut self.expected, &mut self.affine]
            .into_iter()
            .zip(values)
        {
            assert!(y.is_finite());
            if *slot == MISSED && y >= self.level {
                *slot = t;
            }
        }
    }
}

pub fn compare(n: usize, sample: &Sample) -> [Record; 2] {
    let mut model = start();
    let h = force(&model, sample).map(|u| u.a);
    let kappa = instability(CONTRAST);
    let readout_share = 1. / (1. + (MIXED / kappa).powi(2));
    let projected = readout_share * norm2(contrast(h));
    let expected = readout_share * 3. * CONTRAST / n as f64;
    let mut a = [0.; 4];
    let mut b = [0.; 4];
    let mut records = [Record::new(1. / (n as f64).sqrt()), Record::new(1. / 256.)];
    for t in 1..=LIMIT {
        step(&mut model, sample);
        // Simultaneous affine update of the readout and bias. The input
        // weights have zero displacement in the linearized dynamics.
        let mean = a.iter().sum::<f64>() / 4.;
        for j in 0..4 {
            let da = h[j] - CONTRAST * a[j] - (COMMON - CONTRAST) * mean + MIXED * b[j];
            b[j] += RATE * MIXED * a[j];
            a[j] += RATE * da;
        }
        let quadratic = (2. * MIXED * a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>()
            - CONTRAST * norm2(a)
            - (COMMON - CONTRAST) * a.iter().sum::<f64>().powi(2) / 4.)
            / SIGNAL.powi(2);
        let values = [gain(&model), forecast(projected, kappa, t), forecast(expected, kappa, t), quadratic];
        for record in &mut records {
            record.update(t, values);
        }
    }
    records
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "parity-first-gain",
    title: "Can the initial gradient predict the first population gain on three-bit parity?",
    file: file!(),
    method: "For seeds 200001 through 200064 use prefixes of 1024, 16384 and 262144 examples. \
        The first uniform on each draw times eight rounded down gives a mask of negative bits. \
        Flip their product for a second uniform below one quarter. Use four ReLUs with positive-product \
        sign patterns as weights, zero biases and zero readout. Divide inner products by √3 before \
        adding biases and the output sum by 2. Train all weights and biases on half mean squared loss \
        by full-batch gradient descent with step 4 for 120 updates. Score all eight vertices against \
        half the parity. Count updates to recover 1/√n of the available gain, using 121 on failure. \
        Compare the leading population Hessian forecast using the realized initial gradient, the same \
        forecast with expected squared projection, and the full affine update with quadratic scoring. \
        Report mean time, miss count and each mean absolute error over 64 seeds.",
    run: measurements,
};

fn measurements() -> Vec<Finding> {
    let sizes = [1024, 16384, 262144];
    let mut totals = [[0usize; 5]; 3];
    for seed in 200001..=200064 {
        Sample::prefixes(seed, &sizes, |n, sample| {
            let r = compare(n, sample)[0];
            let row = &mut totals[sizes.binary_search(&n).unwrap()];
            row[0] += r.observed;
            row[1] += usize::from(r.observed == MISSED);
            for (v, time) in row[2..].iter_mut().zip([r.projected, r.expected, r.affine]) {
                *v += r.observed.abs_diff(time);
            }
        });
    }
    let expected = [[805, 0, 318, 357, 131], [1059, 0, 144, 241, 87], [1421, 0, 69, 245, 48]];
    let labels = ["mean update", "misses", "projection error", "sample count error", "affine error"];
    let mut findings = vec![];
    for ((n, row), target) in sizes.into_iter().zip(totals).zip(expected) {
        for (i, name) in labels.iter().enumerate() {
            let divisor = if i == 1 { 1. } else { 64. };
            findings.push(Finding {
                name: format!("{n} examples, {name}"),
                value: row[i] as f64 / divisor,
                expected: Expected::Near {
                    value: target[i] as f64 / divisor,
                    within: 0.,
                },
            });
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn squared_error(model: &Model, s: &Sample) -> f64 {
        (0..8)
            .map(|i| {
                let z = predict(model, i);
                0.5 * s.mass[i] * z * z - s.moment[i] * z
            })
            .sum()
    }

    #[test]
    fn the_forecast_uses_the_population_derivative_of_the_actual_training_code() {
        let pop = Sample::population();
        let init = start();
        assert_eq!(gain(&init), 0.);
        for u in force(&init, &pop) {
            assert!(u.a.abs() < 1e-15 && u.b == 0. && u.w == [0.; 3]);
        }
        let delta = 1e-5;
        for col in 0..20 {
            let derivative = |h: f64| {
                let mut m = init;
                let u = &mut m[col / 5];
                match col % 5 {
                    0 => u.a = h,
                    1 => u.b = h,
                    i => u.w[i - 2] += h,
                }
                force(&m, &pop)
            };
            let plus = derivative(delta);
            let minus = derivative(-delta);
            for (row, (p, q)) in plus.into_iter().zip(minus).enumerate() {
                let same = row == col / 5;
                let aa = -(COMMON - CONTRAST) / 4. - if same { CONTRAST } else { 0. };
                let mixed = if same { MIXED } else { 0. };
                let expected = match col % 5 {
                    0 => (aa, mixed),
                    1 => (mixed, 0.),
                    _ => (0., 0.),
                };
                assert!(
                    ((p.a - q.a) / (2. * delta) - expected.0).abs() < 1e-10,
                    "readout derivative for column {col}, unit {row}"
                );
                assert!(((p.b - q.b) / (2. * delta) - expected.1).abs() < 1e-10);
                for (dw1, dw2) in p.w.into_iter().zip(q.w) {
                    assert!(((dw1 - dw2) / (2. * delta)).abs() < 1e-10);
                }
            }
        }
    }

    #[test]
    fn moment_reduction_and_force_agree_with_uncompressed_training_examples() {
        let seed = 99811;
        let mut rng = Rng::new(seed);
        let mut examples = Vec::new();
        Sample::prefixes(seed, &[8, 41], |n, s| {
            for _ in examples.len()..n {
                let i = (8. * rng.uniform()) as usize;
                let y = if rng.uniform() < 0.25 { -parity(i) } else { parity(i) };
                examples.push((i, y));
            }
            let mut net = start();
            for _ in 0..3 {
                step(&mut net, s);
            }
            let loss = |m: &Model| examples.iter().map(|&(i, y)| (y - predict(m, i)).powi(2) / 2.).sum::<f64>() / n as f64;
            assert!((loss(&net) - 0.5 - squared_error(&net, s)).abs() < 1e-12);
            for (j, u) in force(&net, s).iter().enumerate() {
                for (k, deriv) in [u.a, u.b, u.w[0], u.w[1], u.w[2]].into_iter().enumerate() {
                    let shifted = |v: f64| {
                        let mut m = net;
                        match k {
                            0 => m[j].a += v,
                            1 => m[j].b += v,
                            _ => m[j].w[k - 2] += v,
                        }
                        loss(&m)
                    };
                    let h = 1e-6;
                    assert!(((shifted(h) - shifted(-h)) / (2. * h) + deriv).abs() < 1e-8)
                }
            }
        });
    }
}
