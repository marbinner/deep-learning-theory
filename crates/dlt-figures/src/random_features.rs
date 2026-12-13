//! Ridge regression on random features: its test error at a small size, as the number of
//! features grows past the number of samples, for a penalty that the reader chooses.
//!
//! The model is the wiki's random features model with the ReLU activation. Inputs are uniform
//! on the sphere of radius `sqrt(d)`, first-layer weights are uniform on the unit sphere, and
//! the labels are a linear function of the input, with a coefficient vector of norm one, plus
//! normal noise.

use std::cell::RefCell;
use std::f64::consts::PI;

use crate::chart::{Axis, Chart, Column, Mark, Rule, Scale, Series};
use crate::linalg::{cholesky, solve_lower, solve_lower_transposed};
use crate::rng::Rng;
use crate::{Args, Control, Figure, Kind};

/// The penalties that the reader can choose. The first stands for no penalty at all: it is
/// small enough to change nothing that can be seen, and large enough for the arithmetic.
const PENALTIES: [(&str, f64); 6] = [
    ("10⁻⁸", 1e-8),
    ("10⁻⁴", 1e-4),
    ("10⁻³", 1e-3),
    ("10⁻²", 1e-2),
    ("10⁻¹", 1e-1),
    ("1", 1.0),
];

pub static FIGURE: Figure = Figure {
    id: "double-descent-random-features",
    title: "Test error of random features regression, simulated",
    about: "A simulation of the random features model with *n* = 40 samples in *d* = 10 dimensions. The inputs \
            are uniform on the sphere of radius √*d*, the target is linear with a coefficient vector of norm \
            one, and the labels carry Gaussian noise. The *m* features are ReLU units with weights uniform on \
            the unit sphere; only the readout is fitted, by ridge regression with penalty *λ*. For each *m* the \
            test error is computed in closed form, and the mean over 20 draws of the data and the features is \
            shown. The grey curve is the same with almost no penalty.",
    file: file!(),
    controls: &[
        Control {
            name: "penalty",
            label: "Ridge penalty, *λ*",
            kind: Kind::Steps(&PENALTIES),
            // The figure opens with a penalty that removes the peak, beside the curve that has it.
            default: 3.0,
        },
        Control {
            name: "noise",
            label: "Standard deviation of the label noise",
            kind: Kind::Range {
                min: 0.0,
                max: 1.0,
                step: 0.1,
            },
            default: 0.5,
        },
    ],
    sampled: true,
    build: crate::Build::Code(build),
};

/// The number of samples, the input dimension, and how often the data and the features are
/// drawn. The sizes are small so that a browser redraws the figure at once.
const SAMPLES: usize = 40;
const DIMENSION: usize = 10;
const DRAWS: usize = 20;

/// The ends of the horizontal axis: the ratio of features to samples.
const RATIOS: (f64, f64) = (0.2, 5.0);

/// The numbers of features at which the model is fitted: evenly spaced on the logarithmic
/// axis, with the number of samples among them.
fn sizes() -> Vec<usize> {
    let mut sizes: Vec<usize> = (0..=20)
        .map(|k| (SAMPLES as f64 * RATIOS.0 * (RATIOS.1 / RATIOS.0).powf(k as f64 / 20.0)).round() as usize)
        .collect();
    sizes.dedup();
    sizes
}

/// One draw of the training inputs, the first-layer weights and the label noise.
struct Data {
    /// Input `i` is `inputs[i * d..(i + 1) * d]`, and weight `j` likewise.
    inputs: Vec<f64>,
    weights: Vec<f64>,
    /// The noise in each label for a standard deviation of one.
    noise: Vec<f64>,
}

impl Data {
    fn new(rng: &mut Rng, features: usize) -> Data {
        let (n, d) = (SAMPLES, DIMENSION);
        let mut inputs = vec![0.0; n * d];
        for input in inputs.chunks_exact_mut(d) {
            rng.sphere(input, (d as f64).sqrt());
        }
        let mut weights = vec![0.0; features * d];
        for weight in weights.chunks_exact_mut(d) {
            rng.sphere(weight, 1.0);
        }
        let noise = (0..n).map(|_| rng.normal()).collect();
        Data { inputs, weights, noise }
    }
}

/// A draw reduced to what the test error depends on. None of it depends on the penalty or on
/// the level of the noise.
struct Draw {
    /// The feature `j` at the training inputs is `features[j * n..(j + 1) * n]`.
    features: Vec<f64>,
    /// For each number of features `m` in `sizes`, the lower triangle of the sum over the
    /// first `m` features of the outer product of the feature with itself.
    grams: Vec<Vec<f64>>,
    /// The mean over a new input of the product of features `j` and `k`, at `[j * M + k]`.
    overlaps: Vec<f64>,
    /// The inner product of each first-layer weight with the coefficient vector of the target.
    alignments: Vec<f64>,
    /// The target at the training inputs, and the noise there for a standard deviation of one.
    signal: Vec<f64>,
    noise: Vec<f64>,
}

/// The mean of `relu(u) relu(v)` for standard normal `u` and `v` with correlation `rho`. For
/// two weights of norm one with inner product `rho`, it is also the mean of the product of
/// their two ReLU features over an input that is uniform on the sphere of radius `sqrt(d)`:
/// the product has degree two in the input, and the squared norm of a standard normal vector
/// has mean `d`.
fn relu_overlap(rho: f64) -> f64 {
    let rho = rho.clamp(-1.0, 1.0);
    ((1.0 - rho * rho).sqrt() + rho * (PI - rho.acos())) / (2.0 * PI)
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

impl Draw {
    fn new(data: &Data, sizes: &[usize]) -> Draw {
        let (n, d) = (SAMPLES, DIMENSION);
        let largest = data.weights.len() / d;
        // The coefficient vector of the target is the first unit vector. Every other vector of
        // norm one gives the same distribution, since inputs and weights have no preferred
        // direction.
        let signal: Vec<f64> = data.inputs.chunks_exact(d).map(|input| input[0]).collect();
        let alignments: Vec<f64> = data.weights.chunks_exact(d).map(|weight| weight[0]).collect();

        let mut features = vec![0.0; largest * n];
        for (feature, weight) in features.chunks_exact_mut(n).zip(data.weights.chunks_exact(d)) {
            for (value, input) in feature.iter_mut().zip(data.inputs.chunks_exact(d)) {
                *value = dot(weight, input).max(0.0);
            }
        }
        let mut overlaps = vec![0.0; largest * largest];
        for (j, a) in data.weights.chunks_exact(d).enumerate() {
            for (k, b) in data.weights.chunks_exact(d).enumerate().take(j + 1) {
                let overlap = if j == k { 0.5 } else { relu_overlap(dot(a, b)) };
                overlaps[j * largest + k] = overlap;
                overlaps[k * largest + j] = overlap;
            }
        }
        let mut gram = vec![0.0; n * n];
        let mut grams = Vec::with_capacity(sizes.len());
        let mut added = 0;
        for &m in sizes {
            for feature in features[added * n..m * n].chunks_exact(n) {
                for (a, &value) in feature.iter().enumerate() {
                    for (entry, other) in gram[a * n..a * n + a + 1].iter_mut().zip(feature) {
                        *entry += value * other;
                    }
                }
            }
            added = m;
            grams.push(gram.clone());
        }
        Draw {
            features,
            grams,
            overlaps,
            alignments,
            signal,
            noise: data.noise.clone(),
        }
    }

    /// Fits the model with the first `sizes[at]` features, with the given penalty, to labels
    /// with the given noise, and leaves its coefficients in `work.coefficients`. The fitted
    /// model is `f(x) = (1/m) Σ_j c_j relu(w_j·x)` with `c = Φᵀ (ΦΦᵀ/m + nλ)⁻¹ y`, where `Φ`
    /// holds the features at the training inputs; in the wiki's form of the model its
    /// coefficients are `c / sqrt(m)`. Returns `false` if the arithmetic fails.
    fn fit(&self, sizes: &[usize], at: usize, penalty: f64, noise: f64, work: &mut Work) -> bool {
        let (n, m) = (SAMPLES, sizes[at]);
        for (entry, gram) in work.matrix.iter_mut().zip(&self.grams[at]) {
            *entry = gram / m as f64;
        }
        for i in 0..n {
            work.matrix[i * n + i] += n as f64 * penalty;
        }
        if !cholesky(&mut work.matrix, n) {
            return false;
        }
        for (label, (signal, deviation)) in work.dual.iter_mut().zip(self.signal.iter().zip(&self.noise)) {
            *label = signal + noise * deviation;
        }
        solve_lower(&work.matrix, n, &mut work.dual);
        solve_lower_transposed(&work.matrix, n, &mut work.dual);
        for (coefficient, feature) in work.coefficients[..m].iter_mut().zip(self.features.chunks_exact(n)) {
            *coefficient = dot(feature, &work.dual);
        }
        true
    }

    /// The test error of that fit: the mean over a new input of the squared difference between
    /// the model and the target `β·x`. It is `1 − (1/m) Σ_j c_j (w_j·β) + (1/m²) cᵀ Q c`, with
    /// `Q` the overlaps of the features, because the mean of `relu(w·x) (β·x)` over the input
    /// is `(w·β)/2`.
    fn error(&self, sizes: &[usize], at: usize, penalty: f64, noise: f64, work: &mut Work) -> f64 {
        if !self.fit(sizes, at, penalty, noise, work) {
            return f64::INFINITY;
        }
        let m = sizes[at];
        let largest = self.alignments.len();
        let coefficients = &work.coefficients[..m];
        let linear = dot(coefficients, &self.alignments[..m]);
        let quadratic: f64 = coefficients
            .iter()
            .enumerate()
            .map(|(j, cj)| cj * dot(&self.overlaps[j * largest..j * largest + m], coefficients))
            .sum();
        let m = m as f64;
        1.0 - linear / m + quadratic / (m * m)
    }
}

/// Memory that every fit uses again.
struct Work {
    matrix: Vec<f64>,
    dual: Vec<f64>,
    coefficients: Vec<f64>,
}

/// The mean test error over the draws at each number of features.
fn errors(draws: &[Draw], sizes: &[usize], penalty: f64, noise: f64) -> Vec<f64> {
    let mut work = Work {
        matrix: vec![0.0; SAMPLES * SAMPLES],
        dual: vec![0.0; SAMPLES],
        coefficients: vec![0.0; sizes.last().copied().unwrap_or(0)],
    };
    (0..sizes.len())
        .map(|at| {
            draws
                .iter()
                .map(|draw| draw.error(sizes, at, penalty, noise, &mut work))
                .sum::<f64>()
                / draws.len() as f64
        })
        .collect()
}

fn sample(seed: u64, sizes: &[usize]) -> Vec<Draw> {
    let mut rng = Rng::new(seed ^ 0x5eed_f00d);
    let largest = sizes.last().copied().unwrap_or(0);
    (0..DRAWS).map(|_| Draw::new(&Data::new(&mut rng, largest), sizes)).collect()
}

thread_local! {
    /// The last sample, which stays the same while the reader changes the penalty or the noise.
    static LAST: RefCell<Option<(u64, Vec<Draw>)>> = const { RefCell::new(None) };
}

fn build(args: &Args) -> Chart {
    let (penalty, noise) = (args.values[0], args.values[1]);
    let sizes = sizes();
    let (chosen, bare) = LAST.with_borrow_mut(|last| {
        if !matches!(last, Some((seed, _)) if *seed == args.seed) {
            *last = Some((args.seed, sample(args.seed, &sizes)));
        }
        let draws = &last.as_ref().expect("the sample was just drawn").1;
        (errors(draws, &sizes, penalty, noise), errors(draws, &sizes, PENALTIES[0].1, noise))
    });
    let name = |penalty: f64| PENALTIES.iter().find(|entry| entry.1 == penalty).map_or("", |entry| entry.0);
    let ratio = |m: usize| m as f64 / SAMPLES as f64;
    let line = |values: &[f64]| -> Vec<(f64, f64)> { sizes.iter().zip(values).map(|(&m, &value)| (ratio(m), value)).collect() };
    let values = |values: &[f64]| -> Vec<Option<f64>> { values.iter().map(|&value| Some(value)).collect() };

    // The curve for almost no penalty is there to compare with. When that is the penalty the
    // reader has chosen, it is the only curve.
    let mut series = Vec::new();
    if penalty != PENALTIES[0].1 {
        series.push(Series {
            name: format!("Almost no penalty, *λ* = {}", PENALTIES[0].0),
            slot: 0,
            mark: Mark::Line,
            curve: line(&bare),
            base: Vec::new(),
            values: values(&bare),
            label: None,
        });
    }
    series.push(Series {
        name: format!("Penalty *λ* = {}", name(penalty)),
        slot: 1,
        mark: Mark::Line,
        curve: line(&chosen),
        base: Vec::new(),
        values: values(&chosen),
        label: None,
    });
    let compared = if series.len() > 1 {
        format!(
            "One line is for a ridge penalty of {}, the other for almost no penalty. With almost no penalty the error has a peak where the number of features equals the number of samples.",
            name(penalty)
        )
    } else {
        format!(
            "The line is for a ridge penalty of {}, which is almost none: the error has a peak where the number of features equals the number of samples.",
            name(penalty)
        )
    };

    Chart {
        x: Axis {
            title: "Features per sample, *m*/*n* (logarithmic scale)".to_string(),
            min: RATIOS.0,
            max: RATIOS.1,
            scale: Scale::Log,
            ticks: vec![0.2, 0.5, 1.0, 2.0, 5.0],
        },
        y: Axis {
            title: "Test error".to_string(),
            min: 0.0,
            max: 1.5,
            scale: Scale::Linear,
            ticks: vec![0.0, 0.5, 1.0, 1.5],
        },
        lead: vec!["*m*/*n*".to_string(), "*m*".to_string()],
        columns: sizes
            .iter()
            .map(|&m| Column {
                x: ratio(m),
                cells: vec![format!("{:.2}", ratio(m)), m.to_string()],
            })
            .collect(),
        series,
        rules: vec![
            Rule {
                at: 1.0,
                vertical: true,
                label: "interpolation threshold, *m* = *n*".to_string(),
            },
            Rule {
                at: 1.0,
                vertical: false,
                label: "error of predicting zero".to_string(),
            },
        ],
        alt: format!(
            "The test error of random features regression in a simulation with {SAMPLES} samples in {DIMENSION} dimensions, against the number of features per sample from {} to {} on a logarithmic axis. {compared}",
            RATIOS.0, RATIOS.1
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlap_of_two_features_has_its_known_values() {
        // The same feature twice: the mean of relu(z)² is one half.
        assert!((relu_overlap(1.0) - 0.5).abs() < 1e-12);
        // Independent features: the square of the mean of relu(z), which is 1 / (2π).
        assert!((relu_overlap(0.0) - 1.0 / (2.0 * PI)).abs() < 1e-12);
        // Opposite weights are never active together.
        assert!(relu_overlap(-1.0).abs() < 1e-12);
    }

    #[test]
    fn the_sizes_cover_the_axis_and_include_the_threshold() {
        let sizes = sizes();
        assert!(sizes.contains(&SAMPLES));
        assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!((sizes[0], *sizes.last().unwrap()), (8, 200));
    }

    fn work(sizes: &[usize]) -> Work {
        Work {
            matrix: vec![0.0; SAMPLES * SAMPLES],
            dual: vec![0.0; SAMPLES],
            coefficients: vec![0.0; *sizes.last().unwrap()],
        }
    }

    /// The coefficients must make the gradient of the ridge objective vanish. In the wiki's
    /// form of the model, with coefficients `a = c / sqrt(m)` and features `z = φ / sqrt(m)`,
    /// the gradient is `(2/n) Σ_i (f(x_i) − y_i) z(x_i) + 2 λ a`.
    #[test]
    fn the_fit_minimizes_the_ridge_objective() {
        let sizes = [12, 40, 90];
        let (n, d, penalty, noise) = (SAMPLES, DIMENSION, 1e-2, 0.5);
        let data = Data::new(&mut Rng::new(4), 90);
        let draw = Draw::new(&data, &sizes);
        let mut work = work(&sizes);
        for (at, &m) in sizes.iter().enumerate() {
            assert!(draw.fit(&sizes, at, penalty, noise, &mut work));
            let a: Vec<f64> = work.coefficients[..m].iter().map(|c| c / (m as f64).sqrt()).collect();
            let feature =
                |i: usize, j: usize| dot(&data.weights[j * d..(j + 1) * d], &data.inputs[i * d..(i + 1) * d]).max(0.0) / (m as f64).sqrt();
            let residuals: Vec<f64> = (0..n)
                .map(|i| (0..m).map(|j| a[j] * feature(i, j)).sum::<f64>() - data.inputs[i * d] - noise * data.noise[i])
                .collect();
            for (j, coefficient) in a.iter().enumerate() {
                let gradient = (0..n).map(|i| residuals[i] * feature(i, j)).sum::<f64>() / n as f64 + penalty * coefficient;
                assert!(gradient.abs() < 1e-9, "m = {m}, coefficient {j}: gradient {gradient}");
            }
        }
    }

    /// The test error from the formula against the same error measured on many new inputs.
    #[test]
    fn the_error_is_that_measured_on_new_inputs() {
        let sizes = [12, 40, 90];
        let d = DIMENSION;
        let data = Data::new(&mut Rng::new(9), 90);
        let draw = Draw::new(&data, &sizes);
        let mut work = work(&sizes);
        let mut rng = Rng::new(10);
        let inputs: Vec<Vec<f64>> = (0..60_000)
            .map(|_| {
                let mut input = vec![0.0; d];
                rng.sphere(&mut input, (d as f64).sqrt());
                input
            })
            .collect();
        for (at, &m) in sizes.iter().enumerate() {
            let error = draw.error(&sizes, at, 1e-3, 0.5, &mut work);
            let coefficients = &work.coefficients[..m];
            let measured = inputs
                .iter()
                .map(|input| {
                    let model: f64 = coefficients
                        .iter()
                        .zip(data.weights.chunks_exact(d))
                        .map(|(c, weight)| c * dot(weight, input).max(0.0))
                        .sum::<f64>()
                        / m as f64;
                    (model - input[0]).powi(2)
                })
                .sum::<f64>()
                / inputs.len() as f64;
            assert!(
                (error / measured - 1.0).abs() < 0.03,
                "m = {m}: formula {error}, measured {measured}"
            );
        }
    }

    #[test]
    fn a_heavy_penalty_predicts_zero_and_a_light_one_peaks_at_the_threshold() {
        let sizes = sizes();
        let draws = sample(0, &sizes);
        let threshold = sizes.iter().position(|&m| m == SAMPLES).unwrap();
        // Predicting zero has error one, the squared norm of the coefficient vector.
        assert!(errors(&draws, &sizes, 1e6, 0.5).iter().all(|error| (error - 1.0).abs() < 1e-3));
        let bare = errors(&draws, &sizes, PENALTIES[0].1, 0.5);
        assert!(bare[threshold] > 5.0 * bare[0] && bare[threshold] > 5.0 * bare[sizes.len() - 1]);
        // With the penalty 10⁻³ the error at the threshold is below that of the smallest model.
        let ridge = errors(&draws, &sizes, 1e-3, 0.5);
        assert!(ridge[threshold] < ridge[0]);
    }
}
