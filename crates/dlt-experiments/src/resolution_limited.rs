//! The test loss of the linear teacher-student model of Bahri, Dyer, Kaplan, Lee and Sharma,
//! with a power-law spectrum, against the number of training points: the exponent of its fall
//! against the decay exponent of the spectrum.

use dlt_figures::linalg::{cholesky, inverse_trace, solve_lower, solve_lower_transposed};
use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

/// The number of teacher features.
const FEATURES: usize = 2000;
/// The numbers of training points, each set the first points of the next.
const POINTS: [usize; 4] = [20, 40, 80, 160];
/// The decay exponents of the spectrum: eigenvalue `i` is `i^-(1 + α)`.
const DECAYS: [f64; 3] = [0.5, 1.0, 2.0];
/// How many datasets are drawn, and the seed.
const DRAWS: usize = 4;
const SEED: u64 = 2021;
/// How far the measured exponent may lie from the decay exponent, as a share of it.
const TOLERANCE: f64 = 0.05;

pub static EXPERIMENT: Experiment = Experiment {
    id: "resolution-limited-dataset-exponent",
    title: "Exponent of the test loss of a linear teacher-student model against the number of training points, for three power-law spectra",
    method: "The model is the linear teacher-student model of Section 2.3 of Bahri, Dyer, Kaplan, Lee and \
             Sharma, with the student using every teacher feature. The features of an input are independent \
             normal variables, feature *i* with variance *i*^−(1 + *β*), for infinitely many features. The teacher's \
             weights are independent with mean zero and equal variance, and the student is the least-squares fit \
             of least norm, which is where gradient descent from zero on the mean squared error converges. \
             Averaged over the teacher's weights, its test loss is proportional to the sum over the features of \
             their variance times the share of their direction that lies outside the span of the training points \
             in feature space, which is computed exactly from the Gram matrix of the points by a Cholesky \
             factorization. The first 2000 features are drawn. The rest, which have so many features of such \
             small variance that their Gram matrix concentrates at its mean, add that mean, the sum of their \
             variances times the identity, to the Gram matrix, and their own share of the loss is computed \
             from it in the same way; the sums over them are taken by the midpoint rule. For *β* = 0.5, 1 and 2, \
             4 sets of 160 training points are drawn (seed 2021), and the loss, as a share of its value with no \
             data, is averaged over the 4 sets for the first 20, 40, 80 and 160 points of each. The exponent is \
             the slope of the least-squares line through the logarithms of the mean losses against those of \
             the numbers of points, with its sign changed.",
    file: file!(),
    run,
};

/// The mean over the draws of the test loss, as a share of its value with no data, for each
/// number of training points. The loss of the minimum-norm fit, averaged over teacher weights
/// with independent entries of equal variance, is proportional to the trace of `C (I - Π)`,
/// where `C` is the diagonal second-moment matrix of the features and `Π` the projector onto
/// the span of the training points in feature space.
pub fn losses(decay: f64) -> Vec<f64> {
    let spectrum: Vec<f64> = (1..=FEATURES).map(|i| (i as f64).powf(-(1.0 + decay))).collect();
    // The features beyond the last one drawn, of which there are infinitely many: the sums of
    // their eigenvalues and of their squares, by the midpoint rule, which is exact to a
    // relative error of order `FEATURES^-2`.
    let edge = FEATURES as f64 + 0.5;
    let tail = edge.powf(-decay) / decay;
    let tail_squares = edge.powf(-(1.0 + 2.0 * decay)) / (1.0 + 2.0 * decay);
    let total: f64 = spectrum.iter().sum::<f64>() + tail;
    let largest = POINTS[POINTS.len() - 1];
    let mut rng = Rng::new(SEED);
    let mut means = vec![0.0; POINTS.len()];
    for _ in 0..DRAWS {
        // The training points in feature space: row `a` holds the features of point `a`.
        let points: Vec<f64> = (0..largest * FEATURES)
            .map(|k| rng.normal() * spectrum[k % FEATURES].sqrt())
            .collect();
        // Their Gram matrix and the same weighted by the spectrum.
        let mut gram = vec![0.0; largest * largest];
        let mut weighted = vec![0.0; largest * largest];
        for a in 0..largest {
            let row_a = &points[a * FEATURES..(a + 1) * FEATURES];
            for b in 0..=a {
                let row_b = &points[b * FEATURES..(b + 1) * FEATURES];
                let (mut g, mut w) = (0.0, 0.0);
                for i in 0..FEATURES {
                    let product = row_a[i] * row_b[i];
                    g += product;
                    w += product * spectrum[i];
                }
                gram[a * largest + b] = g;
                gram[b * largest + a] = g;
                weighted[a * largest + b] = w;
                weighted[b * largest + a] = w;
            }
        }
        for (slot, &n) in POINTS.iter().enumerate() {
            // The leading blocks: the first `n` points.
            // The tail adds its expected Gram matrix, `tail` times the identity: it has so many
            // features, each so small, that its Gram matrix concentrates there.
            let mut factor: Vec<f64> = (0..n * n)
                .map(|k| gram[(k / n) * largest + k % n] + if k / n == k % n { tail } else { 0.0 })
                .collect();
            assert!(cholesky(&mut factor, n), "the Gram matrix of the points is singular");
            // The trace of the Gram matrix's inverse times the weighted one: the part of the
            // spectrum that the points capture.
            let mut captured = 0.0;
            let mut column = vec![0.0; n];
            for b in 0..n {
                for a in 0..n {
                    column[a] = weighted[a * largest + b];
                }
                solve_lower(&factor, n, &mut column);
                solve_lower_transposed(&factor, n, &mut column);
                captured += column[b];
            }
            // What the points capture of the tail: each tail feature `i` contributes
            // `λ_i² zᵀ G⁻¹ z` with `z` standard normal, whose mean is `λ_i²` times the trace of
            // the inverse.
            captured += tail_squares * inverse_trace(&factor, n);
            means[slot] += (total - captured) / total / DRAWS as f64;
        }
    }
    means
}

/// The slope of the least-squares line through the logarithms of the losses against those of
/// the numbers of points, with its sign changed: the exponent of the fall.
pub fn exponent(losses: &[f64]) -> f64 {
    let xs: Vec<f64> = POINTS.iter().map(|&n| (n as f64).ln()).collect();
    let ys: Vec<f64> = losses.iter().map(|l| l.ln()).collect();
    let (mx, my) = (xs.iter().sum::<f64>() / xs.len() as f64, ys.iter().sum::<f64>() / ys.len() as f64);
    let covariance: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let variance: f64 = xs.iter().map(|x| (x - mx) * (x - mx)).sum();
    -covariance / variance
}

fn run() -> Vec<Finding> {
    DECAYS
        .iter()
        .map(|&decay| Finding {
            name: format!("decay exponent *β* = {decay}: exponent of the fall of the test loss with the number of training points"),
            value: exponent(&losses(decay)),
            expected: Expected::Near {
                value: decay,
                within: TOLERANCE * decay,
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exponent_of_an_exact_power_law_is_its_power() {
        let losses: Vec<f64> = POINTS.iter().map(|&n| 3.0 * (n as f64).powf(-0.7)).collect();
        assert!((exponent(&losses) - 0.7).abs() < 1e-12);
    }

    #[test]
    fn with_no_data_nothing_is_captured_and_the_loss_falls_with_the_points() {
        for &decay in &DECAYS {
            let losses = losses(decay);
            assert!(losses.iter().all(|&l| l > 0.0 && l < 1.0), "{losses:?}");
            assert!(losses.windows(2).all(|w| w[1] < w[0]), "{losses:?}");
        }
    }

    #[test]
    #[ignore]
    fn print() {
        for &decay in &DECAYS {
            let l = losses(decay);
            println!("decay {decay}: losses {l:?}, exponent {:.4}", exponent(&l));
            for w in l.windows(2) {
                print!(" local {:.4}", (w[0] / w[1]).ln() / 2f64.ln());
            }
            println!();
        }
    }
}
