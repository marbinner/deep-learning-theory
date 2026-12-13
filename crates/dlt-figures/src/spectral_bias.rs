//! Spectral bias in the lazy regime: the function of an infinitely wide ReLU network with one
//! hidden layer, trained on a target on the circle that is a sum of three frequencies, at a
//! chosen training time.
//!
//! In the lazy regime the function follows kernel gradient flow with the limiting tangent
//! kernel. For inputs uniform on the circle the kernel depends on the angle between two
//! inputs alone, so its eigenfunctions are the sines and cosines, and a component of the
//! target with eigenvalue `λ` is present after time `t` with the factor `1 - exp(-λ t)`.

use std::f64::consts::PI;

use crate::chart::{Axis, Chart, Column, Mark, Scale, Series};
use crate::tangent_kernel::limit;
use crate::{Args, Control, Figure, Kind};

pub static FIGURE: Figure = Figure {
    id: "spectral-bias-kernel-flow",
    title: "A wide ReLU network in the lazy regime fits the low frequencies of a target first",
    about: "The inputs are uniform on the unit circle, and the target is sin 2*θ* + sin 6*θ* + sin 14*θ*, with \
            *θ* the position on the circle. The model is the ReLU network with one hidden layer and no bias in \
            the limit of infinite width, trained from the zero function by gradient flow on half the mean \
            squared error. Its function then follows kernel gradient flow with the limiting neural tangent \
            kernel. On the circle the eigenfunctions of that kernel are the sines and cosines, so after the \
            training time *t* a component of the target whose eigenvalue is *λ* is present with the factor \
            1 − exp(−*λt*), and the curve is the sum of the three components with their factors. The \
            eigenvalues are computed from the closed form of the kernel by a sum over 4096 equally spaced \
            angles: 0.0788, 0.00323 and 0.00053 for the frequencies 2, 6 and 14. The training time is the \
            learning rate times the number of steps of gradient descent. Nothing here is simulated, and no \
            network of finite width is trained.",
    file: file!(),
    controls: &[Control {
        name: "time",
        label: "Training time, as a power of ten",
        kind: Kind::Range {
            min: 0.0,
            max: 4.5,
            step: 0.1,
        },
        default: 2.0,
    }],
    sampled: false,
    build: crate::Build::Code(build),
};

/// The frequencies of the three components of the target, each with amplitude one.
pub const FREQUENCIES: [u32; 3] = [2, 6, 14];

/// The eigenvalue of the limiting tangent kernel on the circle for the sines and cosines of
/// the given frequency: the mean over the angle `ω` of the kernel at `ω` times `cos(k ω)`,
/// by a sum over 4096 equally spaced angles.
pub fn eigenvalue(frequency: u32) -> f64 {
    const ANGLES: u32 = 4096;
    let step = 2.0 * PI / f64::from(ANGLES);
    (0..ANGLES)
        .map(|j| {
            let angle = step * f64::from(j);
            // The kernel takes the angle between the inputs, which is at most a half turn.
            limit(angle.min(2.0 * PI - angle)) * (f64::from(frequency) * angle).cos()
        })
        .sum::<f64>()
        / f64::from(ANGLES)
}

/// The share of a component with the given eigenvalue that is learned after the given time.
pub fn learned(eigenvalue: f64, time: f64) -> f64 {
    1.0 - (-eigenvalue * time).exp()
}

fn build(args: &Args) -> Chart {
    let time = 10f64.powf(args.values[0]);
    let shares: Vec<f64> = FREQUENCIES.iter().map(|&k| learned(eigenvalue(k), time)).collect();
    let target = |degree: f64| -> f64 { FREQUENCIES.iter().map(|&k| (f64::from(k) * degree.to_radians()).sin()).sum() };
    let fitted = |degree: f64| -> f64 {
        FREQUENCIES
            .iter()
            .zip(&shares)
            .map(|(&k, share)| share * (f64::from(k) * degree.to_radians()).sin())
            .sum()
    };
    let fine: Vec<f64> = (0..=720).map(|k| 0.5 * f64::from(k)).collect();
    // The readout and the table: every tenth degree up to a half turn, after which the target
    // repeats.
    let shown: Vec<f64> = (0..=18).map(|k| 10.0 * f64::from(k)).collect();
    let percent = |share: f64| format!("{:.0}%", 100.0 * share);

    Chart {
        x: Axis {
            title: "Position of the input on the circle, in degrees".to_string(),
            min: 0.0,
            max: 360.0,
            scale: Scale::Linear,
            ticks: (0..=6).map(|k| 60.0 * f64::from(k)).collect(),
        },
        y: Axis {
            title: "Value of the function".to_string(),
            min: -3.0,
            max: 3.0,
            scale: Scale::Linear,
            ticks: (-3..=3).map(f64::from).collect(),
        },
        lead: vec!["Position".to_string()],
        columns: shown
            .iter()
            .map(|&degree| Column {
                x: degree,
                cells: vec![format!("{degree}°")],
            })
            .collect(),
        series: vec![
            Series {
                name: "Target: the sum of the frequencies 2, 6 and 14".to_string(),
                slot: 0,
                mark: Mark::Line,
                curve: fine.iter().map(|&degree| (degree, target(degree))).collect(),
                base: Vec::new(),
                values: shown.iter().map(|&degree| Some(target(degree))).collect(),
                label: None,
            },
            Series {
                name: format!(
                    "Function of the network at training time {}: it has learned {} of the frequency 2, {} of 6 and {} of 14",
                    rounded(time),
                    percent(shares[0]),
                    percent(shares[1]),
                    percent(shares[2])
                ),
                slot: 1,
                mark: Mark::Line,
                curve: fine.iter().map(|&degree| (degree, fitted(degree))).collect(),
                base: Vec::new(),
                values: shown.iter().map(|&degree| Some(fitted(degree))).collect(),
                label: None,
            },
        ],
        rules: Vec::new(),
        alt: format!(
            "A target on the circle that is the sum of three sine waves of frequencies 2, 6 and 14, and the function of the network at training time {}. The network has learned {} of the lowest frequency, {} of the middle one and {} of the highest.",
            rounded(time),
            percent(shares[0]),
            percent(shares[1]),
            percent(shares[2])
        ),
    }
}

/// A time to two significant digits, without a fraction from ten on.
fn rounded(time: f64) -> String {
    if time < 10.0 {
        format!("{time:.1}")
    } else {
        let digits = time.log10().floor() as i32;
        let unit = 10f64.powi(digits - 1);
        format!("{:.0}", (time / unit).round() * unit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The integral of the kernel against `cos(k ω)` has a closed form. For even `k` it is
    /// `(1/(1 - k²) + 1/(k - 1)² + 1/(k + 1)²) / π²`, for `k = 1` it is `1/4`, and for odd
    /// `k ≥ 3` it is zero: the network without a bias cannot represent those frequencies.
    #[test]
    fn the_eigenvalues_are_those_of_the_closed_form() {
        assert!((eigenvalue(0) - 3.0 / (PI * PI)).abs() < 1e-6);
        assert!((eigenvalue(1) - 0.25).abs() < 1e-6);
        for k in [3, 5, 9, 15] {
            assert!(eigenvalue(k).abs() < 1e-6, "frequency {k}: {}", eigenvalue(k));
        }
        for k in [2_u32, 4, 6, 14, 30] {
            let k2 = f64::from(k * k);
            let closed = (1.0 / (1.0 - k2) + 1.0 / f64::from((k - 1) * (k - 1)) + 1.0 / f64::from((k + 1) * (k + 1))) / (PI * PI);
            assert!(
                (eigenvalue(k) / closed - 1.0).abs() < 1e-3,
                "frequency {k}: {} against {closed}",
                eigenvalue(k)
            );
        }
        // What the figure's description quotes.
        for (k, quoted) in [(2, 0.0788), (6, 0.00323), (14, 0.00053)] {
            assert!((eigenvalue(k) / quoted - 1.0).abs() < 0.002, "frequency {k}: {}", eigenvalue(k));
        }
        // Among the even frequencies the eigenvalue falls as the inverse square.
        assert!((eigenvalue(40) * 1600.0 * PI * PI - 1.0).abs() < 0.01);
    }

    /// On equally spaced inputs a sine is an eigenvector of the kernel matrix, with the
    /// eigenvalue that the figure uses, so each component of the target is learned on its own.
    #[test]
    fn a_sine_is_an_eigenvector_of_the_kernel_on_the_circle() {
        let n = 256;
        let position = |i: usize| 2.0 * PI * i as f64 / n as f64;
        let kernel = |i: usize, j: usize| {
            let apart = (position(i) - position(j)).abs();
            limit(apart.min(2.0 * PI - apart))
        };
        for k in FREQUENCIES {
            let sine = |i: usize| (f64::from(k) * position(i)).sin();
            for i in [3, 40, 101] {
                let image = (0..n).map(|j| kernel(i, j) * sine(j)).sum::<f64>() / n as f64;
                assert!((image - eigenvalue(k) * sine(i)).abs() < 2e-5, "frequency {k} at {i}: {image}");
            }
        }
    }

    /// Kernel gradient descent with a small learning rate on 64 equally spaced inputs, step
    /// by step, ends where the closed form says.
    #[test]
    fn the_closed_form_is_where_kernel_gradient_descent_ends() {
        let n = 64;
        let position = |i: usize| 2.0 * PI * i as f64 / n as f64;
        let target: Vec<f64> = (0..n).map(|i| (2.0 * position(i)).sin() + (6.0 * position(i)).sin()).collect();
        let kernel: Vec<Vec<f64>> = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| {
                        let apart = (position(i) - position(j)).abs();
                        limit(apart.min(2.0 * PI - apart))
                    })
                    .collect()
            })
            .collect();
        let (rate, steps) = (0.05, 2000);
        let mut function = vec![0.0; n];
        for _ in 0..steps {
            let residual: Vec<f64> = function.iter().zip(&target).map(|(f, y)| f - y).collect();
            for (value, row) in function.iter_mut().zip(&kernel) {
                *value -= rate * row.iter().zip(&residual).map(|(k, r)| k * r).sum::<f64>() / n as f64;
            }
        }
        let time = rate * f64::from(steps);
        for i in [1, 9, 30] {
            let closed =
                learned(eigenvalue(2), time) * (2.0 * position(i)).sin() + learned(eigenvalue(6), time) * (6.0 * position(i)).sin();
            assert!((function[i] - closed).abs() < 0.01, "at {i}: {} against {closed}", function[i]);
        }
    }

    #[test]
    fn low_frequencies_are_learned_first() {
        let shares = |time: f64| FREQUENCIES.map(|k| learned(eigenvalue(k), time));
        let at = shares(100.0);
        assert!(at[0] > 0.99 && at[1] > 0.2 && at[1] < 0.4 && at[2] < 0.1, "{at:?}");
        assert!(shares(30_000.0).iter().all(|&share| share > 0.99));
    }
}
