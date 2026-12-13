//! The tangent kernel of a ReLU network with one hidden layer at initialization: its limit
//! for an infinitely wide hidden layer, next to the kernels of random networks of a finite
//! width.
//!
//! The network is `f(x) = m^(-1/2) Σ a_i φ(w_i·x / √d)` with every `a_i` and every entry of
//! `w_i` standard normal, which is the NTK parameterization without a bias. Its tangent
//! kernel is the inner product of the gradients of the output at two inputs:
//!
//! `Θ̂(x, x') = (1/m) Σ φ(z_i) φ(z_i') + (x·x'/d) (1/m) Σ a_i² ψ(z_i) ψ(z_i')`,
//!
//! where `z_i = w_i·x / √d`, the first sum comes from the output weights and the second from
//! the hidden weights, and `ψ` is the derivative of `φ`.

use std::f64::consts::PI;

use crate::chart::{Axis, Chart, Column, Mark, Scale, Series};
use crate::rng::Rng;
use crate::{Args, Control, Figure, Kind};

pub static FIGURE: Figure = Figure {
    id: "tangent-kernel-at-initialization",
    title: "Tangent kernel of a random ReLU network against the angle between two inputs",
    about: "The network has one hidden layer of *m* ReLU units and no bias, in the NTK parameterization: every \
            weight is standard normal, and each layer is divided by the square root of the width of its input. \
            The two inputs have norm √*d* and the horizontal axis is the angle between them; the kernel of such a \
            network depends on the inputs through that angle alone. The curve is the limit of infinite width, in \
            closed form: with *ω* the angle in radians it is (sin *ω* + 2(π − *ω*) cos *ω*) / 2π. The band and \
            the thin line are a simulation: 200 networks of width *m* are drawn, the tangent kernel of each is \
            computed exactly from its weights at every fifth degree, and at each angle the band reaches from \
            the 5th to the 95th percentile of the 200 values. The thin line is the first of the 200 networks.",
    file: file!(),
    controls: &[Control {
        name: "m",
        label: "Width of the hidden layer, *m*",
        kind: Kind::Steps(&[("4", 4.0), ("16", 16.0), ("64", 64.0), ("256", 256.0), ("1024", 1024.0)]),
        default: 2.0,
    }],
    sampled: true,
    build: crate::Build::Code(build),
};

/// How many networks are drawn.
const NETWORKS: usize = 200;

/// The angles at which the kernel is computed: every fifth degree from 0 to 180.
fn degrees() -> Vec<f64> {
    (0..=36).map(|k| 5.0 * f64::from(k)).collect()
}

/// The limiting tangent kernel of the network between two inputs of norm `√d` at the given
/// angle, in radians.
///
/// This is the recursion of the theorem for one hidden layer and no bias. The first layer
/// has covariance `C¹ = x·x'/d`, which is one for an input with itself and the cosine of the
/// angle for the pair. For the ReLU both Gaussian expectations have a closed form.
pub fn limit(angle: f64) -> f64 {
    let first = angle.cos();
    // E[φ(g(x)) φ(g(x'))] and E[ψ(g(x)) ψ(g(x'))] for unit variances and correlation cos(angle).
    let covariance = (angle.sin() + (PI - angle) * angle.cos()) / (2.0 * PI);
    let derivative = (PI - angle) / (2.0 * PI);
    first * derivative + covariance
}

/// The tangent kernels of `networks` random networks of the given width, each between the
/// input at angle zero and the inputs at the given angles (in radians) on one great circle of
/// the sphere of radius `√d`. The result holds one row for each network.
///
/// A unit sees the inputs of a great circle only through the two coordinates of its weight
/// vector in the plane of the circle, which are standard normal in any dimension `d`. So the
/// simulation draws those two and the output weight, and is exact for every `d ≥ 2`.
pub fn simulate(width: usize, networks: usize, angles: &[f64], seed: u64) -> Vec<Vec<f64>> {
    let directions: Vec<(f64, f64)> = angles.iter().map(|angle| (angle.cos(), angle.sin())).collect();
    let mut rng = Rng::new(seed);
    (0..networks)
        .map(|_| {
            let mut kernel = vec![0.0; angles.len()];
            for _ in 0..width {
                // The pre-activation at the first input. A unit that is off there has a zero
                // gradient there, and adds nothing to the kernel.
                let at_first = rng.normal();
                if at_first <= 0.0 {
                    continue;
                }
                let (across, output) = (rng.normal(), rng.normal());
                for (entry, &(cosine, sine)) in kernel.iter_mut().zip(&directions) {
                    let at_second = at_first * cosine + across * sine;
                    if at_second > 0.0 {
                        *entry += at_first * at_second + output * output * cosine;
                    }
                }
            }
            for entry in &mut kernel {
                *entry /= width as f64;
            }
            kernel
        })
        .collect()
}

/// The value below which the given share of `sorted` lies, by the nearest rank.
fn percentile(sorted: &[f64], share: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * share).round() as usize]
}

fn build(args: &Args) -> Chart {
    let width = args.values[0] as usize;
    let degrees = degrees();
    let radians: Vec<f64> = degrees.iter().map(|degree| degree.to_radians()).collect();
    let kernels = simulate(width, NETWORKS, &radians, args.seed);

    let (mut low, mut high) = (Vec::new(), Vec::new());
    for column in 0..degrees.len() {
        let mut values: Vec<f64> = kernels.iter().map(|kernel| kernel[column]).collect();
        values.sort_by(f64::total_cmp);
        low.push(percentile(&values, 0.05));
        high.push(percentile(&values, 0.95));
    }

    // The readout and the table hold every third angle that was computed: every 15 degrees.
    let shown: Vec<usize> = (0..degrees.len()).step_by(3).collect();
    let at_shown = |values: &dyn Fn(usize) -> f64| -> Vec<Option<f64>> { shown.iter().map(|&k| Some(values(k))).collect() };
    let fine: Vec<(f64, f64)> = (0..=180)
        .map(|degree| (f64::from(degree), limit(f64::from(degree).to_radians())))
        .collect();

    Chart {
        x: Axis {
            title: "Angle between the two inputs, in degrees".to_string(),
            min: 0.0,
            max: 180.0,
            scale: Scale::Linear,
            ticks: (0..=6).map(|k| 30.0 * f64::from(k)).collect(),
        },
        y: Axis {
            title: "Tangent kernel".to_string(),
            min: -0.25,
            max: 1.75,
            scale: Scale::Linear,
            ticks: (0..=7).map(|k| 0.25 * f64::from(k)).collect(),
        },
        lead: vec!["Angle".to_string()],
        columns: shown
            .iter()
            .map(|&k| Column {
                x: degrees[k],
                cells: vec![format!("{}°", degrees[k])],
            })
            .collect(),
        series: vec![
            Series {
                name: "Limit of infinite width".to_string(),
                slot: 1,
                mark: Mark::Line,
                curve: fine,
                base: Vec::new(),
                values: at_shown(&|k| limit(radians[k])),
                label: None,
            },
            Series {
                name: format!(
                    "Band that holds nine in ten of {NETWORKS} random networks of width *m* = {width} (the table gives its height)"
                ),
                slot: 2,
                mark: Mark::Area,
                curve: degrees.iter().copied().zip(high.iter().copied()).collect(),
                base: low.clone(),
                values: at_shown(&|k| high[k] - low[k]),
                label: None,
            },
            Series {
                name: "One of these networks".to_string(),
                slot: 3,
                mark: Mark::Line,
                curve: degrees.iter().copied().zip(kernels[0].iter().copied()).collect(),
                base: Vec::new(),
                values: at_shown(&|k| kernels[0][k]),
                label: None,
            },
        ],
        rules: Vec::new(),
        alt: format!(
            "The tangent kernel between two inputs against the angle between them, from 0 to 180 degrees. The limit of infinite width falls from 1 at 0 degrees to {:.2} at 90 degrees, dips a little below zero and ends at 0 at 180 degrees. Of {NETWORKS} random networks with {width} hidden units, nine in ten lie in a band around that curve which is {:.2} high at 0 degrees and {:.2} high at 90 degrees.",
            limit(PI / 2.0),
            high[0] - low[0],
            high[18] - low[18],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_the_recursion_of_the_theorem_for_the_relu() {
        // An input with itself: both layers contribute one half.
        assert!((limit(0.0) - 1.0).abs() < 1e-12);
        // Orthogonal inputs: the hidden weights contribute nothing, the output weights 1 / 2π.
        assert!((limit(PI / 2.0) - 1.0 / (2.0 * PI)).abs() < 1e-12);
        // Opposite inputs: no unit is on at both.
        assert!(limit(PI).abs() < 1e-12);
        // The closed form of the whole.
        for degree in [10.0_f64, 45.0, 120.0, 170.0] {
            let angle = degree.to_radians();
            let closed = (angle.sin() + 2.0 * (PI - angle) * angle.cos()) / (2.0 * PI);
            assert!((limit(angle) - closed).abs() < 1e-12);
        }
        // It is negative shortly before 180 degrees.
        assert!(limit(150.0_f64.to_radians()) < -0.05);
    }

    /// With one hidden layer the mean of the kernel over the weights is the limit at every
    /// width, and its variance at angle zero is `3 / m`: the summand `z² + a²` of a unit that
    /// is on has second moment `3 + 2 + 3`, a unit is on half of the time, and the mean is one.
    #[test]
    fn the_simulated_kernel_has_the_mean_and_the_variance_that_are_known_exactly() {
        let angles: Vec<f64> = [0.0_f64, 30.0, 90.0, 150.0].iter().map(|degree| degree.to_radians()).collect();
        let (width, networks) = (8, 40_000);
        let kernels = simulate(width, networks, &angles, 3);
        for (column, &angle) in angles.iter().enumerate() {
            let mean = kernels.iter().map(|kernel| kernel[column]).sum::<f64>() / networks as f64;
            assert!(
                (mean - limit(angle)).abs() < 0.012,
                "angle {angle}: mean {mean}, limit {}",
                limit(angle)
            );
        }
        let variance = kernels.iter().map(|kernel| (kernel[0] - 1.0).powi(2)).sum::<f64>() / networks as f64;
        assert!((variance / (3.0 / width as f64) - 1.0).abs() < 0.06, "variance {variance}");
    }

    #[test]
    fn a_wider_network_is_closer_to_the_limit() {
        let angles = [0.0, PI / 3.0];
        let spread = |width: usize| -> f64 {
            let kernels = simulate(width, 400, &angles, 5);
            kernels.iter().map(|kernel| (kernel[1] - limit(angles[1])).abs()).sum::<f64>() / 400.0
        };
        let (narrow, wide) = (spread(16), spread(1024));
        // The deviation falls as the inverse square root of the width: by a factor of eight here.
        assert!(wide < narrow / 5.0 && wide > narrow / 12.0, "{narrow} against {wide}");
    }

    #[test]
    fn the_sample_changes_with_the_seed_and_only_with_it() {
        let angles = [0.0, 1.0];
        assert_eq!(simulate(16, 3, &angles, 1), simulate(16, 3, &angles, 1));
        assert_ne!(simulate(16, 3, &angles, 1), simulate(16, 3, &angles, 2));
    }
}
