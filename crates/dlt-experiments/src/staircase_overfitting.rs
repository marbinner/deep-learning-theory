//! The overfitting coefficient of ridgeless kernel regression on two staircase spectra, one that
//! decays slower than every power law and one that decays faster than every power law. On both,
//! the coefficient is large just past the end of each step and close to one in the middle of the
//! next: the rate of decay alone does not decide whether the fit is benign.
//!
//! Everything is computed from closed forms on the spectrum; nothing is drawn. The steps hold up
//! to 2^729 eigenvalues and the eigenvalues go down to 2^-262144, so the eigenvalues are kept as
//! powers of two and the step sizes as floating-point numbers.

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "staircase-spectrum-overfitting",
    title: "Overfitting coefficient of ridgeless kernel regression on two staircase spectra",
    method: "Two kernel spectra made of steps, each step a run of equal eigenvalues. The slow staircase has the \
             eigenvalues 1, 1 and then, for k = 1 to 8, the value 2^-((k+1)^3 + k^2) on the indices from \
             2^(k^3) + 1 to 2^((k+1)^3): it decays slower than every power law with exponent above one. The \
             fast staircase has 1, 1 and then, for k = 1 to 9, the value 2^-(4^k) on the indices from \
             2^(2^(k-1)) + 1 to 2^(2^k): it decays faster than every power law. For a sample size *n*, the \
             effective regularization *κ* of the omniscient risk estimate is the root of the sum over the \
             eigenvalues *ν* of *ν*/(*ν* + *κ*) = *n*, found by bisection on the logarithm of *κ*, and the \
             overfitting coefficient is *n* divided by the sum of (*ν*/(*ν* + *κ*))(*κ*/(*ν* + *κ*)), which equals \
             *n*/(*n* − the sum of the squared shares) and has no cancellation. Peaks: for the last index *N* \
             of steps 1 to 6 (slow) and 1 to 7 (fast), with *S* the sum of the eigenvalues after *N*, the \
             sample size is *n* = *N* + *m*, *m* the smallest integer at least the square root of 2*NS*/*ν_N*; \
             the bisection solves for the excess of *n* over *N* directly, so that it is exact when *m* is \
             far smaller than *N*. The coefficient must be at least (*N* + *m*)/(2*m*), the bound of the \
             statement. Benign points: for the index *k*, the integer part of the geometric mean of the first \
             and last index of the next step, *r* the first effective rank at *k* and *n* the smallest integer \
             at least the square root of *kr*, the coefficient must be at most the bound \
             (1 − *k*/*n*)^-1 (1 − *n*/(*k* + *r*))^-1 of Theorem 8 of Zhou et al. (2023), which tends to one.",
    file: file!(),
    run,
};

/// A spectrum of steps: the base-2 logarithm of each step's eigenvalue, decreasing, and how many
/// eigenvalues the step holds.
type Staircase = Vec<(f64, f64)>;

/// The slow staircase: 1, 1, then 2^-((k+1)^3 + k^2) on (2^(k^3), 2^((k+1)^3)] for k = 1 to 8.
fn slow() -> Staircase {
    let mut steps = vec![(0.0, 2.0)];
    for k in 1..=8_i32 {
        let value = -f64::from((k + 1).pow(3) + k * k);
        steps.push((value, 2f64.powi((k + 1).pow(3)) - 2f64.powi(k.pow(3))));
    }
    steps
}

/// The fast staircase: 1, 1, then 2^-(4^k) on (2^(2^(k-1)), 2^(2^k)] for k = 1 to 9.
fn fast() -> Staircase {
    let mut steps = vec![(0.0, 2.0)];
    for k in 1..=9_i32 {
        let value = -f64::from(4_i32.pow(k as u32));
        steps.push((value, 2f64.powi(2_i32.pow(k as u32)) - 2f64.powi(2_i32.pow(k as u32 - 1))));
    }
    steps
}

/// The share ν/(ν + κ) of an eigenvalue, from the base-2 logarithms of ν and κ.
fn share(log_value: f64, log_kappa: f64) -> f64 {
    let gap = log_kappa - log_value;
    if gap > 1000.0 {
        0.0
    } else if gap < -1000.0 {
        1.0
    } else {
        1.0 / (1.0 + gap.exp2())
    }
}

/// 2 to the power given, zero far below the smallest number.
fn pow2(log: f64) -> f64 {
    if log < -1000.0 { 0.0 } else { log.exp2() }
}

/// The base-2 logarithm of κ at which a quantity that falls as κ grows equals the target.
fn solve(falling: impl Fn(f64) -> f64, target: f64) -> f64 {
    let (mut low, mut high) = (-400_000.0_f64, 200.0_f64);
    for _ in 0..300 {
        let middle = 0.5 * (low + high);
        if falling(middle) > target {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

/// The sum of ν/(ν + κ) · κ/(ν + κ) over the spectrum: the sample size less the sum of the
/// squared shares.
fn spread(steps: &Staircase, log_kappa: f64) -> f64 {
    steps
        .iter()
        .map(|&(value, count)| count * share(value, log_kappa) * share(log_kappa, value))
        .sum()
}

/// The peak past the end of step `j`: the last index N of the step, the excess m, the overfitting
/// coefficient at n = N + m, and the bound (N + m) / (2m).
fn peak(steps: &Staircase, j: usize) -> (f64, f64, f64, f64) {
    let last: f64 = steps[..=j].iter().map(|step| step.1).sum();
    let level = steps[j].0;
    let tail: f64 = steps[j + 1..].iter().map(|&(value, count)| count * pow2(value - level)).sum();
    // The tail is never empty, so m is at least one even where its sum is too small for a float.
    let excess = (2.0 * last * tail).sqrt().ceil().max(1.0);
    // The excess of n over N: what the steps after j add, less what steps up to j fall short of N.
    let over = |log_kappa: f64| {
        let gained: f64 = steps[j + 1..].iter().map(|&(value, count)| count * share(value, log_kappa)).sum();
        let short: f64 = steps[..=j].iter().map(|&(value, count)| count * share(log_kappa, value)).sum();
        gained - short
    };
    let log_kappa = solve(over, excess);
    let n = last + excess;
    (last, excess, n / spread(steps, log_kappa), n / (2.0 * excess))
}

/// The benign point in step `j + 1`: the index k, the sample size n, the overfitting coefficient
/// at n, and the bound of Theorem 8 of Zhou et al.
fn benign(steps: &Staircase, j: usize) -> (f64, f64, f64, f64) {
    let start: f64 = steps[..=j].iter().map(|step| step.1).sum();
    let end = start + steps[j + 1].1;
    let k = (start * end).sqrt().floor();
    let level = steps[j + 1].0;
    let rank = (end - k)
        + steps[j + 2..]
            .iter()
            .map(|&(value, count)| count * pow2(value - level))
            .sum::<f64>();
    let n = (k * rank).sqrt().ceil();
    let size = |log_kappa: f64| steps.iter().map(|&(value, count)| count * share(value, log_kappa)).sum::<f64>();
    let log_kappa = solve(size, n);
    let bound = 1.0 / ((1.0 - k / n) * (1.0 - n / (k + rank)));
    (k, n, n / spread(steps, log_kappa), bound)
}

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    for (name, steps, last_step) in [("slow", slow(), 6), ("fast", fast(), 7)] {
        for j in 1..=last_step {
            let (end, excess, coefficient, bound) = peak(&steps, j);
            findings.push(Finding {
                name: format!(
                    "{name} staircase, coefficient at *n* = *N* + *m* with *N* = 2^{} and *m* = 2^{:.1}",
                    end.log2().round(),
                    excess.log2()
                ),
                value: coefficient,
                expected: Expected::AtLeast(bound),
            });
        }
        for j in 1..=last_step {
            let (k, n, coefficient, bound) = benign(&steps, j);
            findings.push(Finding {
                name: format!(
                    "{name} staircase, coefficient at *n* = 2^{:.1}, index *k* = 2^{:.1} in step {}",
                    n.log2(),
                    k.log2(),
                    j + 1
                ),
                value: coefficient,
                expected: Expected::AtMost(bound),
            });
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_staircases_are_the_ones_the_method_describes() {
        let slow = slow();
        assert_eq!(slow[1], (-9.0, 254.0));
        assert!(slow.windows(2).all(|pair| pair[0].0 > pair[1].0));
        let fast = fast();
        assert_eq!(fast[1], (-4.0, 2.0));
        assert_eq!(fast[2], (-16.0, 12.0));
        // The slow staircase decays slower than i^-(1+e) and the fast one faster than i^-a: at
        // the start of step k the exponent of the eigenvalue over that of the index tends to one
        // in the first, and grows without bound in the second.
        let slow_exponent = |k: i32| f64::from((k + 1).pow(3) + k * k) / f64::from(k.pow(3));
        assert!(slow_exponent(8) < slow_exponent(4) && slow_exponent(200) < 1.03);
        let fast_exponent = |k: u32| 4f64.powi(k as i32) / 2f64.powi(k as i32);
        assert!(fast_exponent(9) > 500.0);
    }

    #[test]
    fn the_peaks_grow_and_the_middles_come_down_to_one() {
        let findings = run();
        let slow_peaks: Vec<f64> = findings[..6].iter().map(|finding| finding.value).collect();
        assert!(slow_peaks.windows(2).all(|pair| pair[1] > 1.5 * pair[0]), "{slow_peaks:?}");
        assert!(findings[11].value < 1.000_001);
        let fast_peaks: Vec<f64> = findings[12..19].iter().map(|finding| finding.value).collect();
        assert!(fast_peaks[6] > 1e38, "{fast_peaks:?}");
        assert!(findings[25].value < 1.000_001);
    }
}
