//! The risk of minimum-norm least squares at a finite size, against the limit that the theorem
//! of Hastie, Montanari, Rosset and Tibshirani gives for it.

use dlt_figures::least_squares::{limit, simulate};

use crate::{Expected, Experiment, Finding};

/// The number of samples, the numbers of features, and how often the inputs are drawn.
const SAMPLES: usize = 200;
const FEATURES: [usize; 4] = [50, 100, 400, 800];
const DRAWS: usize = 8;
const SEED: u64 = 2022;
/// The squared norm of the signal, for noise of variance one.
const SIGNAL: f64 = 2.0;
/// How far the mean risk may lie from the limit, as a share of the limit.
const TOLERANCE: f64 = 0.05;

pub static EXPERIMENT: Experiment = Experiment {
    id: "least-squares-risk-limit",
    title: "Risk of minimum-norm least squares with *n* = 200 samples, against its limit",
    method: "Draws 8 input matrices with *n* = 200 rows and independent standard normal entries. \
             For each, and for *p* = 50, 100, 400 and 800 features (the first *p* columns), computes the \
             risk of the minimum-norm least squares estimator given the inputs in closed form: the noise \
             variance, which is one, times the trace of the pseudoinverse of the Gram matrix, plus the \
             squared norm of the signal, which is 2, times the share of the signal that lies outside the \
             row space of the inputs. Compares the mean over the 8 matrices with the limiting risk at \
             the same ratio *p*/*n*. No noise and no responses are drawn.",
    file: file!(),
    run,
};

fn run() -> Vec<Finding> {
    let means = simulate(SAMPLES, &FEATURES, DRAWS, SEED);
    FEATURES
        .iter()
        .zip(means)
        .map(|(&p, (variance, outside))| {
            let gamma = p as f64 / SAMPLES as f64;
            let (limit_variance, limit_bias) = limit(gamma, SIGNAL);
            let expected = limit_variance + limit_bias;
            Finding {
                name: format!("mean risk at *p*/*n* = {gamma}"),
                value: variance + SIGNAL * outside,
                expected: Expected::Near {
                    value: expected,
                    within: TOLERANCE * expected,
                },
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limits_are_those_of_the_statement() {
        // With noise of variance one and a signal of squared norm 2: below the threshold
        // gamma / (1 - gamma), above it 2 (1 - 1 / gamma) + 1 / (gamma - 1).
        let expected: Vec<f64> = run()
            .iter()
            .map(|finding| match finding.expected {
                Expected::Near { value, .. } => value,
                _ => panic!("a comparison with the limit is two-sided"),
            })
            .collect();
        let formula = [1.0 / 3.0, 1.0, 2.0, 1.5 + 1.0 / 3.0];
        for (found, formula) in expected.iter().zip(formula) {
            assert!((found - formula).abs() < 1e-12, "{found} against {formula}");
        }
    }
}
