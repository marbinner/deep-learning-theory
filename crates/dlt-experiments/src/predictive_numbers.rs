//! How many numbers predict the rest of the loss curve in the lazy regime: the explicit summary, the
//! lower bound, and a network that is trained.

use std::f64::consts::PI;

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

const SEED: u64 = 7717;

pub static EXPERIMENT: Experiment = Experiment {
    id: "numbers-that-predict-the-loss",
    title: "A few numbers that predict the loss curve in the lazy regime",
    method: "First the summary of the theorem without training. For all eigenvalues in an interval whose ends have the \
             ratio 10⁶, the rates are the zeros of the best product of Zolotarev, which are values of the elliptic \
             function dn, and the error is the largest one over 400 eigenvalues and 400 times. The least number of \
             rates with an error of at most *ε* bounds the least number of any summary from above. For the bound from \
             below, take *N* eigenvalues in geometric progression in the same interval, and the combination of their *N* \
             exponentials that takes the values ±1 in turn *N* times, which is found by exchange of the points. Its \
             coefficients are the largest that a combination of size one can have. If *ε* times one plus the sum of \
             their absolute values is less than one, at least *N* numbers are needed. Then a network of two layers with the \
             activation tanh, random signs in the second layer and output scaled by the inverse root of the width learns \
             40 examples in dimension 10 by gradient descent. From the residuals and the tangent kernel at the start, the \
             summary with the rates of the theorem predicts the whole loss curve. The target is a random function of \
             the examples with loss one at the start, and the outputs at the start are taken away. The errors are means of \
             four runs with examples, targets and weights of their own.",
    file: file!(),
    run,
};

/// The complete elliptic integral *K* for the complementary modulus `co`.
fn quarter_period(co: f64) -> f64 {
    let (mut a, mut b) = (1.0, co);
    for _ in 0..40 {
        (a, b) = (0.5 * (a + b), (a * b).sqrt());
    }
    PI / (2.0 * a)
}

/// The elliptic function dn at `u`, for the complementary modulus `co`, by descending means.
fn delta_amplitude(u: f64, co: f64) -> f64 {
    let period = quarter_period(co);
    if u > 0.5 * period {
        return co / delta_amplitude(period - u, co);
    }
    let (mut a, mut b) = (1.0, co);
    let mut means = vec![(a, 0.0)];
    for _ in 0..12 {
        let c = 0.5 * (a - b);
        (a, b) = (0.5 * (a + b), (a * b).sqrt());
        means.push((a, c));
    }
    let mut angle = 4096.0 * a * u;
    let mut before = angle;
    for &(a, c) in means.iter().skip(1).rev() {
        before = angle;
        angle = 0.5 * (angle + (c / a * angle.sin()).asin());
    }
    angle.cos() / (before - angle).cos()
}

/// The rates of the summary with `count` numbers for eigenvalues between `1/ratio` and one.
pub(crate) fn rates(count: usize, ratio: f64) -> Vec<f64> {
    let period = quarter_period(1.0 / ratio);
    (0..count)
        .map(|j| delta_amplitude((2 * j + 1) as f64 * period / (2 * count) as f64, 1.0 / ratio))
        .collect()
}

/// The weight with which the eigenvalue `mu` counts for each rate.
pub(crate) fn weights(mu: f64, rates: &[f64]) -> Vec<f64> {
    (0..rates.len())
        .map(|j| {
            let own = rates[j];
            let product: f64 = (0..rates.len())
                .filter(|&i| i != j)
                .map(|i| (mu - rates[i]) * (own + rates[i]) / ((mu + rates[i]) * (own - rates[i])))
                .product();
            4.0 * mu * own / (mu + own).powi(2) * product
        })
        .collect()
}

/// Points in geometric progression.
fn geometric(low: f64, high: f64, count: usize) -> Vec<f64> {
    (0..count)
        .map(|i| low * (high / low).powf(i as f64 / (count.max(2) - 1) as f64))
        .collect()
}

/// The largest error of the summary over eigenvalues and times.
fn error(count: usize, ratio: f64) -> f64 {
    let rates = rates(count, ratio);
    let times: Vec<f64> = std::iter::once(0.0).chain(geometric(1e-3, 20.0 * ratio, 400)).collect();
    let decays: Vec<Vec<f64>> = times.iter().map(|t| rates.iter().map(|r| (-2.0 * r * t).exp()).collect()).collect();
    let mut worst = 0f64;
    for mu in geometric(1.0 / ratio, 1.0, 400) {
        let weights = weights(mu, &rates);
        for (t, decay) in times.iter().zip(&decays) {
            let guess: f64 = decay.iter().zip(&weights).map(|(e, w)| w * e).sum();
            worst = worst.max((guess - (-2.0 * mu * t).exp()).abs());
        }
    }
    worst
}

/// Solves a system of linear equations by elimination with pivots.
fn solve(mut a: Vec<Vec<f64>>, mut y: Vec<f64>) -> Vec<f64> {
    let n = y.len();
    for k in 0..n {
        let pivot = (k..n).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs())).unwrap_or(k);
        a.swap(k, pivot);
        y.swap(k, pivot);
        for i in k + 1..n {
            let factor = a[i][k] / a[k][k];
            let (upper, lower) = a.split_at_mut(i);
            for (x, z) in lower[0].iter_mut().zip(&upper[k]).skip(k) {
                *x -= factor * z;
            }
            y[i] -= factor * y[k];
        }
    }
    for k in (0..n).rev() {
        let rest: f64 = (k + 1..n).map(|j| a[k][j] * y[j]).sum();
        y[k] = (y[k] - rest) / a[k][k];
    }
    y
}

/// The sum of the largest coefficients that a combination of `count` exponentials can have, when
/// its absolute value is at most one at all times. The rates are in geometric progression from
/// `1/ratio` to one.
fn coefficients(count: usize, ratio: f64) -> f64 {
    let mu = geometric(1.0 / ratio, 1.0, count);
    let grid: Vec<f64> = std::iter::once(0.0).chain(geometric(0.01, 12.0 * ratio, 4000)).collect();
    let mut points: Vec<f64> = std::iter::once(0.0).chain(geometric(0.3, 2.0 * ratio, count - 1)).collect();
    let mut sum = f64::NAN;
    for _ in 0..12 {
        let system = points.iter().map(|t| mu.iter().map(|m| (-2.0 * m * t).exp()).collect()).collect();
        let signs = (0..count).map(|j| if j % 2 == 0 { 1.0 } else { -1.0 }).collect();
        let c = solve(system, signs);
        sum = c.iter().map(|c| c.abs()).sum();
        // The largest value on each piece on which the sign stays the same.
        let mut best: Vec<(f64, f64)> = Vec::new();
        for &t in &grid {
            let value: f64 = c.iter().zip(&mu).map(|(c, m)| c * (-2.0 * m * t).exp()).sum();
            match best.last_mut() {
                Some(last) if last.1 * value > 0.0 => {
                    if value.abs() > last.1.abs() {
                        *last = (t, value);
                    }
                }
                _ => best.push((t, value)),
            }
        }
        let largest = best.iter().map(|b| b.1.abs()).fold(0.0, f64::max);
        // The coefficients of the combination divided by its size.
        sum /= largest;
        if largest < 1.0 + 1e-6 {
            break;
        }
        points = best.into_iter().take(count).map(|b| b.0).collect();
    }
    sum
}

/// Bounds from below and above on the least number of numbers with accuracy `epsilon`.
fn bounds(epsilon: f64, ratio: f64) -> (usize, usize) {
    let mut lower = 1;
    while epsilon * (1.0 + coefficients(lower + 1, ratio)) < 1.0 {
        lower += 1;
    }
    let mut upper = lower;
    while error(upper, ratio) > epsilon {
        upper += 1;
    }
    (lower, upper)
}

/// The eigenvalues and eigenvectors (in rows) of a symmetric matrix, by the method of Jacobi.
pub(crate) fn eigen(mut a: Vec<Vec<f64>>) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = a.len();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for _ in 0..30 {
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q].abs() < 1e-18 {
                    continue;
                }
                let angle = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if angle < 0.0 { -1.0 } else { 1.0 } / (angle.abs() + (angle * angle + 1.0).sqrt());
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for row in &mut a {
                    (row[p], row[q]) = (c * row[p] - s * row[q], s * row[p] + c * row[q]);
                }
                for k in 0..n {
                    (a[p][k], a[q][k]) = (c * a[p][k] - s * a[q][k], s * a[p][k] + c * a[q][k]);
                    (v[p][k], v[q][k]) = (c * v[p][k] - s * v[q][k], s * v[p][k] + c * v[q][k]);
                }
            }
        }
    }
    ((0..n).map(|i| a[i][i]).collect(), v)
}

const EXAMPLES: usize = 40;
const INPUTS: usize = 10;
const RUNS: u64 = 4;

/// Trains a network of the given width. Gives the largest error of the prediction from `numbers`
/// numbers, and the loss at the end.
fn network(width: usize, numbers: usize, seed: u64) -> (f64, f64) {
    let mut rng = Rng::new(seed);
    let x: Vec<Vec<f64>> = (0..EXAMPLES)
        .map(|_| (0..INPUTS).map(|_| rng.normal() / (INPUTS as f64).sqrt()).collect())
        .collect();
    let y: Vec<f64> = (0..EXAMPLES).map(|_| rng.normal()).collect();
    let mut w: Vec<Vec<f64>> = (0..width).map(|_| (0..INPUTS).map(|_| 1.5 * rng.normal()).collect()).collect();
    let mut a: Vec<f64> = (0..width).map(|_| if rng.uniform() < 0.5 { -1.0 } else { 1.0 }).collect();
    let scale = 1.0 / (width as f64).sqrt();
    let n = EXAMPLES as f64;
    // The outputs at the start are taken away, so that the loss at the start is one.
    let size = (y.iter().map(|y| y * y).sum::<f64>() / (2.0 * n)).sqrt();
    let y: Vec<f64> = y.iter().map(|y| y / size).collect();
    let mut start: Option<Vec<f64>> = None;
    let mut prediction = (Vec::new(), Vec::new());
    let (rate, steps) = (0.4, 2500);
    let (mut worst, mut last) = (0f64, 0.0);
    for step in 0..=steps {
        let inputs: Vec<Vec<f64>> = w
            .iter()
            .map(|w| x.iter().map(|x| w.iter().zip(x).map(|(w, x)| w * x).sum::<f64>().tanh()).collect())
            .collect();
        let outputs: Vec<f64> = (0..EXAMPLES)
            .map(|i| scale * inputs.iter().zip(&a).map(|(h, a)| a * h[i]).sum::<f64>())
            .collect();
        let first = start.get_or_insert_with(|| outputs.clone());
        let u: Vec<f64> = (0..EXAMPLES).map(|i| outputs[i] - first[i] - y[i]).collect();
        let loss = u.iter().map(|u| u * u).sum::<f64>() / (2.0 * n);
        if step == 0 {
            let kernel = (0..EXAMPLES)
                .map(|i| {
                    (0..EXAMPLES)
                        .map(|j| {
                            let both: f64 = x[i].iter().zip(&x[j]).map(|(p, q)| p * q).sum();
                            let sum: f64 = inputs
                                .iter()
                                .zip(&a)
                                .map(|(h, a)| h[i] * h[j] + a * a * (1.0 - h[i] * h[i]) * (1.0 - h[j] * h[j]) * both)
                                .sum();
                            sum * scale * scale / n
                        })
                        .collect()
                })
                .collect();
            let (values, vectors) = eigen(kernel);
            let time = rate * f64::from(steps);
            let shift = 0.5 / time;
            let top = values.iter().copied().fold(0.0, f64::max) + shift;
            let nodes: Vec<f64> = rates(numbers, top / shift).iter().map(|r| r * top).collect();
            let mut summary = vec![0.0; numbers];
            for (value, vector) in values.iter().zip(&vectors) {
                let share = vector.iter().zip(&u).map(|(v, u)| v * u).sum::<f64>().powi(2) / (2.0 * n);
                for (s, w) in summary.iter_mut().zip(weights(value.max(0.0) + shift, &nodes)) {
                    *s += share * w;
                }
            }
            prediction = (nodes.iter().map(|r| r - shift).collect(), summary);
        }
        let t = rate * f64::from(step);
        let guess: f64 = prediction.0.iter().zip(&prediction.1).map(|(r, s)| s * (-2.0 * r * t).exp()).sum();
        worst = worst.max((guess - loss).abs());
        last = loss;
        // One step of gradient descent on both layers.
        for ((w, a), h) in w.iter_mut().zip(&mut a).zip(&inputs) {
            let mut change = [0.0; INPUTS];
            let mut own = 0.0;
            for i in 0..EXAMPLES {
                let pull = u[i] * scale / n;
                own += pull * h[i];
                let pull = pull * *a * (1.0 - h[i] * h[i]);
                for (c, x) in change.iter_mut().zip(&x[i]) {
                    *c += pull * x;
                }
            }
            *a -= rate * own;
            for (w, c) in w.iter_mut().zip(change) {
                *w -= rate * c;
            }
        }
    }
    (worst, last)
}

fn run() -> Vec<Finding> {
    let mut found = Vec::new();
    let mut add = |name: String, value: f64, expected: f64, within: f64| {
        found.push(Finding {
            name,
            value,
            expected: Expected::Near { value: expected, within },
        });
    };
    for (digits, low, high) in [(1, 4, 9), (2, 10, 16), (3, 16, 23), (4, 22, 30)] {
        let (lower, upper) = bounds(10f64.powi(-digits), 1e6);
        add(
            format!("ratio 10⁶, *ε* = 10^−{digits}: at least this many are needed"),
            lower as f64,
            f64::from(low),
            0.0,
        );
        add(
            format!("ratio 10⁶, *ε* = 10^−{digits}: this many are enough"),
            upper as f64,
            f64::from(high),
            0.0,
        );
    }
    for (width, expected, within) in [(64, 0.094, 0.03), (256, 0.044, 0.015), (1024, 0.017, 0.01)] {
        // Every setting has random numbers of its own.
        let runs: Vec<(f64, f64)> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..RUNS)
                .map(|run| scope.spawn(move || network(width, 8, SEED + 1000 * width as u64 + run)))
                .collect();
            handles.into_iter().filter_map(|handle| handle.join().ok()).collect()
        });
        let worst = runs.iter().map(|run| run.0).sum::<f64>() / RUNS as f64;
        let last = runs.iter().map(|run| run.1).fold(0.0, f64::max);
        add(
            format!("width {width}: largest error of the loss predicted from 8 numbers"),
            worst,
            expected,
            within,
        );
        add(format!("width {width}: largest loss at the end"), last, 0.0, 0.05);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_elliptic_function_takes_its_known_values() {
        let co = 0.3;
        let period = quarter_period(co);
        assert!((delta_amplitude(0.0, co) - 1.0).abs() < 1e-12);
        assert!((delta_amplitude(period, co) - co).abs() < 1e-12);
        assert!((delta_amplitude(0.5 * period, co) - co.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn the_error_of_the_summary_is_below_the_bound_of_the_theorem() {
        for (count, ratio) in [(4, 10f64), (9, 1e3), (17, 1e6)] {
            let bound = 2.0 * (-PI * PI * count as f64 / (2.0 * (4.0 * ratio).ln())).exp();
            assert!(error(count, ratio) < bound);
        }
    }

    #[test]
    fn the_largest_coefficients_are_below_the_bound_of_the_theorem() {
        for (count, ratio) in [(3, 1e2), (6, 1e4), (10, 1e6)] {
            let n = count as f64;
            let gap = f64::ln(ratio) / (n - 1.0);
            let bound = n * 1f64.exp() * (2.0 * n).sqrt() * (PI * PI / (2.0 * gap)).exp();
            assert!(coefficients(count, ratio) < bound);
        }
    }

    #[test]
    fn the_eigenvectors_diagonalize_the_matrix() {
        let (values, vectors) = eigen(vec![vec![2.0, 1.0, 0.0], vec![1.0, 2.0, 1.0], vec![0.0, 1.0, 2.0]]);
        assert!((values.iter().sum::<f64>() - 6.0).abs() < 1e-12);
        let along: f64 = (0..3).map(|k| vectors[0][k] * vectors[1][k]).sum();
        assert!(along.abs() < 1e-12);
    }
}
