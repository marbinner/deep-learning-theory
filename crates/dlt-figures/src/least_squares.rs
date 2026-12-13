//! Minimum-norm least squares on isotropic features: the limit of its risk when the number of
//! parameters and the number of samples grow in proportion, next to the risk at a finite size.
//!
//! Everything is in units of the noise variance, so the signal strength is the signal-to-noise
//! ratio.

use std::cell::RefCell;

use crate::chart::{Axis, Chart, Column, Label, Mark, Rule, Scale, Series};
use crate::linalg::{cholesky, inverse_trace, solve_lower};
use crate::rng::Rng;
use crate::{Args, Control, Figure, Kind};

pub static FIGURE: Figure = Figure {
    id: "double-descent-least-squares",
    title: "Risk of minimum-norm least squares on isotropic features",
    about: "The curve is the limiting risk of the minimum-norm least squares estimator as the ratio *p*/*n* of \
            parameters to samples varies, for noise of variance one, split into its variance and its squared \
            bias. The dots are a simulation with *n* samples: input matrices with independent standard normal \
            entries are drawn (64 for *n* = 25, 24 for 50, 6 for 100, 2 for 200), the risk given the inputs is \
            computed in closed form for each, and the mean is shown. A model with *p* features uses the first \
            *p* columns of the same matrix.",
    file: file!(),
    controls: &[
        Control {
            name: "snr",
            label: "Signal-to-noise ratio",
            kind: Kind::Range {
                min: 0.5,
                max: 5.0,
                step: 0.25,
            },
            default: 2.5,
        },
        Control {
            name: "n",
            label: "Samples in the simulation, *n*",
            kind: Kind::Steps(&[("25", 25.0), ("50", 50.0), ("100", 100.0), ("200", 200.0)]),
            default: 1.0,
        },
    ],
    sampled: true,
    build: crate::Build::Code(build),
};

/// The ends of the horizontal axis: the ratio of parameters to samples.
const RATIOS: (f64, f64) = (0.1, 10.0);

/// The limits of the variance and of the squared bias when there are `gamma` parameters for
/// each sample, for noise of variance one and a signal of squared norm `snr`.
pub fn limit(gamma: f64, snr: f64) -> (f64, f64) {
    if gamma < 1.0 {
        (gamma / (1.0 - gamma), 0.0)
    } else {
        (1.0 / (gamma - 1.0), snr * (1.0 - 1.0 / gamma))
    }
}

/// The numbers of parameters at which the simulation is run: evenly spaced on the logarithmic
/// axis, with the number of samples itself among them.
fn sizes(n: usize) -> Vec<usize> {
    let mut sizes: Vec<usize> = (0..=24)
        .map(|k| (n as f64 * RATIOS.0 * 10f64.powf(k as f64 / 12.0)).round() as usize)
        .filter(|&p| p >= 1)
        .collect();
    sizes.dedup();
    sizes
}

/// How many times the inputs are drawn. The risk varies less from draw to draw as the sample
/// grows, and each draw costs more.
fn draws(n: usize) -> usize {
    if n <= 25 {
        64
    } else if n <= 50 {
        24
    } else if n <= 100 {
        6
    } else {
        2
    }
}

/// For each number of parameters `p` in `sizes`, which must increase: the mean over `draws`
/// matrices `X` of `n` samples with independent standard normal entries of
///
/// - the trace of the pseudoinverse of `XᵀX`, which is the variance of the estimator for noise
///   of variance one, and
/// - the share of a signal of norm one that lies outside the row space of `X`, which is its
///   squared bias.
///
/// The inputs with `p` features are the first `p` columns of one matrix, so the curve for one
/// draw is that of a model to which features are added.
pub fn simulate(n: usize, sizes: &[usize], draws: usize, seed: u64) -> Vec<(f64, f64)> {
    let largest = sizes.last().copied().unwrap_or(0);
    let square = n.min(largest);
    let mut rng = Rng::new(seed);
    let mut totals = vec![(0.0, 0.0); sizes.len()];
    // Column `j` of `X` is `columns[j * n..(j + 1) * n]`.
    let mut columns = vec![0.0; n * largest];
    let mut gram = vec![0.0; square * square];
    let mut outer = vec![0.0; n * n];
    let mut work = vec![0.0; n * n];
    let mut sums = vec![0.0; n];
    let mut signal = vec![0.0; n];
    for _ in 0..draws {
        for value in &mut columns {
            *value = rng.normal();
        }
        // `XᵀX` for the first `square` columns; its leading blocks serve every `p <= n`.
        for j in 0..square {
            for k in 0..=j {
                let (a, b) = (&columns[j * n..(j + 1) * n], &columns[k * n..(k + 1) * n]);
                gram[j * square + k] = a.iter().zip(b).map(|(x, y)| x * y).sum();
            }
        }
        // `XXᵀ` and the row sums of `X`, which grow as columns are added, for every `p > n`.
        outer.fill(0.0);
        sums.fill(0.0);
        let mut added = 0;
        for (total, &p) in totals.iter_mut().zip(sizes) {
            if p <= n {
                for j in 0..p {
                    work[j * p..j * p + j + 1].copy_from_slice(&gram[j * square..j * square + j + 1]);
                }
                let factor = &mut work[..p * p];
                total.0 += if cholesky(factor, p) {
                    inverse_trace(factor, p)
                } else {
                    f64::INFINITY
                };
                continue;
            }
            for column in columns[added * n..p * n].chunks_exact(n) {
                for (a, &value) in column.iter().enumerate() {
                    sums[a] += value;
                    for (entry, other) in outer[a * n..a * n + a + 1].iter_mut().zip(column) {
                        *entry += value * other;
                    }
                }
            }
            added = p;
            work.copy_from_slice(&outer);
            if !cholesky(&mut work, n) {
                total.0 = f64::INFINITY;
                continue;
            }
            total.0 += inverse_trace(&work, n);
            // The signal is the vector with every entry equal and norm one. The part of it in
            // the row space of `X` has squared norm `(Xβ)ᵀ (XXᵀ)⁻¹ (Xβ)`.
            for (entry, sum) in signal.iter_mut().zip(&sums) {
                *entry = sum / (p as f64).sqrt();
            }
            solve_lower(&work, n, &mut signal);
            total.1 += (1.0 - signal.iter().map(|v| v * v).sum::<f64>()).max(0.0);
        }
    }
    totals
        .into_iter()
        .map(|(variance, bias)| (variance / draws as f64, bias / draws as f64))
        .collect()
}

/// A simulation and what it was run for.
struct Simulation {
    n: usize,
    seed: u64,
    means: Vec<(f64, f64)>,
}

thread_local! {
    /// The last simulation, which stays the same while the reader changes the signal alone.
    static LAST: RefCell<Option<Simulation>> = const { RefCell::new(None) };
}

fn simulated(n: usize, sizes: &[usize], seed: u64) -> Vec<(f64, f64)> {
    LAST.with_borrow_mut(|last| {
        if !matches!(last, Some(simulation) if simulation.n == n && simulation.seed == seed) {
            *last = Some(Simulation {
                n,
                seed,
                means: simulate(n, sizes, draws(n), seed),
            });
        }
        last.as_ref().expect("the simulation was just run").means.clone()
    })
}

fn build(args: &Args) -> Chart {
    let snr = args.values[0];
    let n = args.values[1] as usize;
    let sizes = sizes(n);
    let sample = simulated(n, &sizes, args.seed);

    // The curves, with most points where they bend most: near the threshold.
    let below: Vec<f64> = (0..=60)
        .map(|k| 1.0 - (1.0 - RATIOS.0) * (0.002 / (1.0 - RATIOS.0)).powf(k as f64 / 60.0))
        .collect();
    let above: Vec<f64> = (0..=70)
        .map(|k| 1.0 + 0.002 * ((RATIOS.1 - 1.0) / 0.002).powf(k as f64 / 70.0))
        .collect();
    let gap = (f64::NAN, f64::NAN);
    let curve =
        |gammas: &[f64], value: &dyn Fn(f64) -> f64| -> Vec<(f64, f64)> { gammas.iter().map(|&gamma| (gamma, value(gamma))).collect() };
    let variance = |gamma: f64| limit(gamma, snr).0;
    let risk = |gamma: f64| limit(gamma, snr).0 + limit(gamma, snr).1;
    let both = |value: &dyn Fn(f64) -> f64| [curve(&below, value), vec![gap], curve(&above, value)].concat();

    let ratio = |p: usize| p as f64 / n as f64;
    let at_sizes = |value: &dyn Fn(f64) -> f64| -> Vec<Option<f64>> { sizes.iter().map(|&p| Some(value(ratio(p)))).collect() };
    // A name is written on an area only where the area is tall enough to hold it.
    let bias_at = |gamma: f64| limit(gamma, snr).1;
    let bias_label = (bias_at(4.6) > 0.7).then(|| Label {
        x: 4.6,
        y: variance(4.6) + bias_at(4.6) / 2.0,
        text: "squared bias".to_string(),
    });

    Chart {
        x: Axis {
            title: "Parameters per sample, *p*/*n* (logarithmic scale)".to_string(),
            min: RATIOS.0,
            max: RATIOS.1,
            scale: Scale::Log,
            ticks: vec![0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0],
        },
        y: Axis {
            title: "Risk, in units of the noise variance".to_string(),
            min: 0.0,
            max: 6.0,
            scale: Scale::Linear,
            ticks: (0..=6).map(f64::from).collect(),
        },
        lead: vec!["*p*/*n*".to_string(), "*p*".to_string()],
        columns: sizes
            .iter()
            .map(|&p| Column {
                x: ratio(p),
                cells: vec![format!("{:.2}", ratio(p)), p.to_string()],
            })
            .collect(),
        series: vec![
            Series {
                name: "Risk in the limit".to_string(),
                slot: 1,
                mark: Mark::Line,
                curve: both(&risk),
                base: Vec::new(),
                values: at_sizes(&risk),
                label: None,
            },
            Series {
                name: format!("Risk in a simulation with *n* = {n}, mean of {} draws", draws(n)),
                slot: 1,
                mark: Mark::Dots,
                curve: Vec::new(),
                base: Vec::new(),
                values: sample.iter().map(|&(variance, bias)| Some(variance + snr * bias)).collect(),
                label: None,
            },
            Series {
                name: "Variance in the limit".to_string(),
                slot: 2,
                mark: Mark::Area,
                curve: both(&variance),
                base: Vec::new(),
                values: at_sizes(&variance),
                // Under the lowest place that the line of the risk of predicting zero can take.
                label: Some(Label {
                    x: 0.76,
                    y: 0.25,
                    text: "variance".to_string(),
                }),
            },
            Series {
                name: "Squared bias in the limit".to_string(),
                slot: 3,
                mark: Mark::Area,
                curve: curve(&above, &risk),
                base: above.iter().map(|&gamma| variance(gamma)).collect(),
                values: at_sizes(&bias_at),
                label: bias_label,
            },
        ],
        rules: vec![
            Rule {
                at: 1.0,
                vertical: true,
                label: "interpolation threshold, *p* = *n*".to_string(),
            },
            Rule {
                at: snr,
                vertical: false,
                label: "risk of predicting zero".to_string(),
            },
        ],
        alt: format!(
            "The risk against the number of parameters per sample, from {} to {} on a logarithmic axis, for a signal-to-noise ratio of {snr}. The curve of the limit rises without bound as the ratio approaches 1 from either side. Below 1 it is all variance. Above 1 the variance falls and a squared bias grows, and the risk tends to that of predicting zero. Dots show the risk in a simulation with {n} samples.",
            RATIOS.0, RATIOS.1
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_is_the_formula_of_the_theorem() {
        // Below the threshold: variance gamma / (1 - gamma), no bias.
        assert_eq!(limit(0.5, 3.0), (1.0, 0.0));
        assert!((limit(0.2, 3.0).0 - 0.25).abs() < 1e-12);
        // Above it: variance 1 / (gamma - 1), squared bias r² (1 - 1 / gamma).
        assert_eq!(limit(2.0, 3.0), (1.0, 1.5));
        assert!((limit(5.0, 2.0).0 - 0.25).abs() < 1e-12 && (limit(5.0, 2.0).1 - 1.6).abs() < 1e-12);
        // At it the risk has no finite value.
        assert!(limit(1.0, 3.0).0.is_infinite());
        // For a signal-to-noise ratio above one the risk has a local minimum beyond the
        // threshold, at sqrt(SNR) / (sqrt(SNR) - 1).
        let risk = |gamma: f64| limit(gamma, 4.0).0 + limit(gamma, 4.0).1;
        assert!(risk(2.0) < risk(1.9) && risk(2.0) < risk(2.1));
    }

    #[test]
    fn the_sizes_cover_the_axis_and_include_the_threshold() {
        for n in [25, 50, 100, 200] {
            let sizes = sizes(n);
            assert!(sizes.contains(&n));
            assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
            assert_eq!(*sizes.last().unwrap(), 10 * n);
            assert!(sizes[0] as f64 / n as f64 <= 0.12);
        }
    }

    /// For normal inputs the means are known exactly at any size: the trace of the inverse of
    /// a Wishart matrix has mean `p / (n - p - 1)` for `p < n - 1`, and by symmetry
    /// `n / (p - n - 1)` for `p > n + 1`; a random subspace of dimension `n` holds the share
    /// `n / p` of a fixed vector.
    #[test]
    fn the_simulation_agrees_with_the_exact_means_for_normal_inputs() {
        let n = 40;
        let sizes = [10, 20, 30, 60, 80, 160];
        let result = simulate(n, &sizes, 400, 11);
        for (&p, &(variance, bias)) in sizes.iter().zip(&result) {
            let (n, p) = (n as f64, p as f64);
            let (exact_variance, exact_bias) = if p < n {
                (p / (n - p - 1.0), 0.0)
            } else {
                (n / (p - n - 1.0), 1.0 - n / p)
            };
            assert!(
                (variance / exact_variance - 1.0).abs() < 0.05,
                "p = {p}: variance {variance}, exact {exact_variance}"
            );
            assert!((bias - exact_bias).abs() < 0.01, "p = {p}: bias {bias}, exact {exact_bias}");
        }
    }

    #[test]
    fn a_large_sample_is_close_to_the_limit() {
        let n = 200;
        let sizes = [100, 400];
        let result = simulate(n, &sizes, 2, 5);
        for (&p, &(variance, bias)) in sizes.iter().zip(&result) {
            let (limit_variance, limit_bias) = limit(p as f64 / n as f64, 1.0);
            assert!(
                (variance / limit_variance - 1.0).abs() < 0.06,
                "p = {p}: {variance} against {limit_variance}"
            );
            assert!((bias - limit_bias).abs() < 0.03, "p = {p}: {bias} against {limit_bias}");
        }
    }

    #[test]
    fn the_sample_changes_with_the_seed_and_only_with_it() {
        let sizes = sizes(25);
        assert_eq!(simulate(25, &sizes, 2, 1), simulate(25, &sizes, 2, 1));
        assert_ne!(simulate(25, &sizes, 2, 1), simulate(25, &sizes, 2, 2));
    }
}
