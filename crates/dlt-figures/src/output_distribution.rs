//! The output of a ReLU network with one hidden layer at one input, as a random variable over
//! the weights: its density at a finite width, next to the normal density that it tends to.
//!
//! The network is `f(x) = Σ v_i φ(w_i·x)` with `w_ij ~ N(0, 2/d)` and `v_i ~ N(0, 2/m)`, at an
//! input of squared norm `d/2`. The pre-activations `w_i·x` are then standard normal. Given
//! the hidden layer the output is normal with mean zero and variance `S = (2/m) Σ φ(w_i·x)²`,
//! and `S` has mean one at every width. So the density of the output is the mean over `S` of
//! normal densities, which is how it is computed here.

use std::f64::consts::PI;

use crate::chart::{Axis, Chart, Column, Mark, Scale, Series};
use crate::rng::Rng;
use crate::{Args, Control, Figure, Kind};

pub static FIGURE: Figure = Figure {
    id: "wide-network-output-distribution",
    title: "Output of a random ReLU network at one input, against its Gaussian limit",
    about: "The network has one hidden layer of *m* ReLU units and no bias. Its weights are independent and normal \
            with mean zero, with variance 2/*d* in the hidden layer and 2/*m* in the output layer, and the input \
            has squared norm *d*/2, so that the output has variance one at every width. The curve of the limit is \
            the standard normal density. The area is a simulation: 4000 hidden layers of width *m* are drawn. \
            Given the hidden layer the output is normal with a variance that the hidden layer fixes, and the area \
            is the mean of these 4000 normal densities. A network in which no hidden unit is on puts out exactly \
            zero. That happens with probability one half to the power *m*, and the area leaves those networks out. The density is \
            not computed at zero itself, where it has no finite value at any width.",
    file: file!(),
    controls: &[Control {
        name: "m",
        label: "Width of the hidden layer, *m*",
        kind: Kind::Steps(&[("2", 2.0), ("3", 3.0), ("5", 5.0), ("10", 10.0), ("30", 30.0), ("100", 100.0)]),
        default: 1.0,
    }],
    sampled: true,
    build: crate::Build::Code(build),
};

/// How many hidden layers are drawn.
const DRAWS: usize = 4000;

/// The variance of the output given the hidden layer, for `draws` random hidden layers of the
/// given width: `(2/m) Σ φ(z_i)²` with standard normal `z_i`.
pub fn variances(width: usize, draws: usize, seed: u64) -> Vec<f64> {
    let mut rng = Rng::new(seed);
    (0..draws)
        .map(|_| {
            let mut sum = 0.0;
            for _ in 0..width {
                let z = rng.normal();
                if z > 0.0 {
                    sum += z * z;
                }
            }
            2.0 * sum / width as f64
        })
        .collect()
}

/// The density of a normal variable with mean zero and the given variance.
pub fn normal(at: f64, variance: f64) -> f64 {
    (-at * at / (2.0 * variance)).exp() / (2.0 * PI * variance).sqrt()
}

/// The density at `at` of a variable that is normal with mean zero given its variance, when
/// the variance is one of `variances` with equal probability. A variance of zero is a point
/// mass at zero and adds nothing to the density.
pub fn density(variances: &[f64], at: f64) -> f64 {
    let total: f64 = variances
        .iter()
        .filter(|&&variance| variance > 0.0)
        .map(|&variance| normal(at, variance))
        .sum();
    total / variances.len() as f64
}

fn build(args: &Args) -> Chart {
    let width = args.values[0] as usize;
    let variances = variances(width, DRAWS, args.seed);
    // Every 0.05 from -4 to 4, at the middles of the steps: zero is not among them.
    let grid: Vec<f64> = (0..160).map(|k| -4.0 + 0.05 * (f64::from(k) + 0.5)).collect();
    // The readout and the table: every half from -3 to 3, without zero.
    let shown: Vec<f64> = (-6..=6).filter(|&k| k != 0).map(|k| 0.5 * f64::from(k)).collect();
    let zero = 0.5_f64.powi(width as i32);
    let left_out = if zero >= 0.001 {
        format!(", without the {} of networks whose output is exactly zero", share(zero))
    } else {
        String::new()
    };

    Chart {
        x: Axis {
            title: "Output of the network".to_string(),
            min: -4.0,
            max: 4.0,
            scale: Scale::Linear,
            ticks: (-4..=4).map(f64::from).collect(),
        },
        y: Axis {
            title: "Probability density".to_string(),
            min: 0.0,
            max: 0.9,
            scale: Scale::Linear,
            ticks: (0..=4).map(|k| 0.2 * f64::from(k)).collect(),
        },
        lead: vec!["Output".to_string()],
        columns: shown
            .iter()
            .map(|&at| Column {
                x: at,
                cells: vec![format!("{at}")],
            })
            .collect(),
        series: vec![
            Series {
                name: format!("Width *m* = {width}: density of the output over random weights{left_out}"),
                slot: 2,
                mark: Mark::Area,
                curve: grid.iter().map(|&at| (at, density(&variances, at))).collect(),
                base: Vec::new(),
                values: shown.iter().map(|&at| Some(density(&variances, at))).collect(),
                label: None,
            },
            Series {
                name: "Limit of infinite width: the standard normal density".to_string(),
                slot: 1,
                mark: Mark::Line,
                curve: (0..=160)
                    .map(|k| -4.0 + 0.05 * f64::from(k))
                    .map(|at| (at, normal(at, 1.0)))
                    .collect(),
                base: Vec::new(),
                values: shown.iter().map(|&at| Some(normal(at, 1.0))).collect(),
                label: None,
            },
        ],
        rules: Vec::new(),
        alt: format!(
            "The probability density of the output of a random network with {width} hidden units, next to the standard normal density. At an output of 0.5 the density of the network is {:.2} and the normal density is {:.2}; at 3 they are {:.4} and {:.4}.",
            density(&variances, 0.5),
            normal(0.5, 1.0),
            density(&variances, 3.0),
            normal(3.0, 1.0),
        ),
    }
}

/// A probability as a reader says it: a quarter, an eighth, or a percentage.
fn share(probability: f64) -> String {
    if probability == 0.25 {
        "quarter".to_string()
    } else if probability == 0.125 {
        "eighth".to_string()
    } else {
        format!("{:.1}%", 100.0 * probability)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A normal variable whose variance is the sum of two squared standard normals has the
    /// Laplace density `exp(-|y|) / 2`.
    #[test]
    fn the_mean_of_normal_densities_is_the_density_of_the_mixture() {
        let mut rng = Rng::new(2);
        let variances: Vec<f64> = (0..200_000).map(|_| rng.normal().powi(2) + rng.normal().powi(2)).collect();
        for at in [0.3_f64, 1.0, 2.5] {
            let exact = (-at.abs()).exp() / 2.0;
            assert!(
                (density(&variances, at) / exact - 1.0).abs() < 0.02,
                "at {at}: {}",
                density(&variances, at)
            );
        }
    }

    /// The variance given the hidden layer has mean one and variance `5 / m`: a unit adds
    /// `2 z²` when it is on, which has mean one and second moment six. It is zero when no
    /// unit is on, with probability `2^-m`.
    #[test]
    fn the_variance_given_the_hidden_layer_has_its_known_moments() {
        for width in [2, 10] {
            let draws = variances(width, 200_000, 7);
            let mean = draws.iter().sum::<f64>() / draws.len() as f64;
            let spread = draws.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / draws.len() as f64;
            let zeros = draws.iter().filter(|&&v| v == 0.0).count() as f64 / draws.len() as f64;
            assert!((mean - 1.0).abs() < 0.02, "width {width}: mean {mean}");
            assert!(
                (spread / (5.0 / width as f64) - 1.0).abs() < 0.05,
                "width {width}: variance {spread}"
            );
            assert!(
                (zeros - 0.5_f64.powi(width as i32)).abs() < 0.005,
                "width {width}: {zeros} are zero"
            );
        }
    }

    #[test]
    fn a_wide_network_is_close_to_the_limit_and_a_narrow_one_is_not() {
        let distance = |width: usize| -> f64 {
            let draws = variances(width, DRAWS, 1);
            (1..=60)
                .map(|k| 0.05 * f64::from(k))
                .map(|at| (density(&draws, at) - normal(at, 1.0)).abs())
                .fold(0.0, f64::max)
        };
        assert!(distance(100) < 0.02, "{}", distance(100));
        assert!(distance(3) > 0.1, "{}", distance(3));
    }

    /// What the area holds is the probability that some hidden unit is on.
    #[test]
    fn the_density_integrates_to_the_share_of_networks_that_are_not_zero() {
        let draws = variances(3, 20_000, 4);
        let total: f64 = (0..4000)
            .map(|k| -20.0 + 0.01 * (f64::from(k) + 0.5))
            .map(|at| 0.01 * density(&draws, at))
            .sum();
        assert!((total - 0.875).abs() < 0.01, "{total}");
    }

    #[test]
    fn the_sample_changes_with_the_seed_and_only_with_it() {
        assert_eq!(variances(5, 10, 1), variances(5, 10, 1));
        assert_ne!(variances(5, 10, 1), variances(5, 10, 2));
    }
}
