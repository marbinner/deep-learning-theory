//! The number of steps of tensor power iteration at a weak signal: the constant in its exponent, a
//! scalar chain, and the iteration on random tensors.

use dlt_figures::rng::Rng;

use crate::random_delay::chi_squared;
use crate::search_by_width::each;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 6673;

pub static EXPERIMENT: Experiment = Experiment {
    id: "steps-of-weak-tensor-iteration",
    title: "The number of steps of tensor power iteration at a weak signal",
    method: "The cost of a path is half the sum of the squares of its kicks. A path starts at zero, each step takes \
             the power *κ* − 1 and adds a kick, and the path has to reach one. For each number of kicks the least cost is \
             found by Newton steps on the positions of the path. For the scalar chain, in which the kicks are Gaussian with \
             variance 1/*Λ*, the mean number of steps until a position beyond one solves a linear integral equation, \
             which is discretized at 600 Gauss points. The slope is that of the logarithm of the mean between two values of *Λ*. \
             The iteration itself runs on tensors of order three with independent Gaussian entries and a planted direction, 400 \
             tensors for each setting, each from one random start, until the overlap is ½. They are compared with 20000 runs \
             of the same iteration in which every step has a new tensor, which is a Markov chain in one number.",
    file: file!(),
    run,
};

/// The least cost of a path with `kicks` kicks that reaches one, for the map *x*^`power`. The descent
/// starts from four paths, because there are local minima.
fn least_cost(power: i32, kicks: usize) -> f64 {
    let starts = [0.2, 0.4, 0.6, 0.8];
    starts
        .map(|start| lowered_cost(power, kicks, start))
        .into_iter()
        .fold(f64::INFINITY, f64::min)
}

fn lowered_cost(power: i32, kicks: usize, start: f64) -> f64 {
    let free = kicks - 1;
    let mut path: Vec<f64> = (0..free)
        .map(|j| 1.0 - (1.0 - start) * f64::from(power).recip().powi(j as i32))
        .collect();
    let cost = |path: &[f64]| {
        let mut before = 0.0;
        let mut sum = 0.0;
        for x in path.iter().copied().chain([1.0]) {
            sum += 0.5 * (x - f64::powi(before, power)).powi(2);
            before = x;
        }
        sum
    };
    // Newton steps with a tridiagonal matrix, damped so that the cost falls.
    let mut damping = 1.0;
    for _ in 0..200 {
        let at = |j: usize| if j < free { path[j] } else { 1.0 };
        let kick = |j: usize| at(j) - if j == 0 { 0.0 } else { path[j - 1].powi(power) };
        let slope = |j: usize| f64::from(power) * path[j].powi(power - 1);
        let bend = |j: usize| f64::from(power * (power - 1)) * path[j].powi(power - 2);
        let mut upper = vec![0.0; free];
        let mut step = vec![0.0; free];
        for j in 0..free {
            let gradient = kick(j) - kick(j + 1) * slope(j);
            let diagonal = 1.0 + slope(j).powi(2) - kick(j + 1) * bend(j) + damping;
            let (above, known, off) = if j == 0 {
                (0.0, 0.0, 0.0)
            } else {
                (upper[j - 1], step[j - 1], -slope(j - 1))
            };
            let pivot = diagonal - off * above;
            upper[j] = -slope(j) / pivot;
            step[j] = (-gradient - off * known) / pivot;
        }
        for j in (0..free.saturating_sub(1)).rev() {
            step[j] -= upper[j] * step[j + 1];
        }
        let next: Vec<f64> = path.iter().zip(&step).map(|(x, s)| (x + s).clamp(0.0, 1.0)).collect();
        if cost(&next) <= cost(&path) {
            path = next;
            damping *= 0.3;
        } else {
            damping = (damping * 5.0).max(1e-3);
        }
    }
    cost(&path)
}

/// Nodes and weights of the Gauss rule on the interval from zero to one.
fn gauss(count: usize) -> Vec<(f64, f64)> {
    let n = count as f64;
    (0..count)
        .map(|i| {
            let mut x = (std::f64::consts::PI * (i as f64 + 0.75) / (n + 0.5)).cos();
            let mut slope = 1.0;
            for _ in 0..50 {
                let (mut last, mut value) = (1.0, x);
                for k in 2..=count {
                    let k = k as f64;
                    (last, value) = (value, ((2.0 * k - 1.0) * x * value - (k - 1.0) * last) / k);
                }
                slope = n * (x * value - last) / (x * x - 1.0);
                let step = value / slope;
                x -= step;
                if step.abs() < 1e-15 {
                    break;
                }
            }
            (0.5 * (x + 1.0), 1.0 / ((1.0 - x * x) * slope * slope))
        })
        .collect()
}

/// The logarithm of the mean number of steps until the chain is beyond one, for kicks of variance
/// one over `scale`.
fn log_mean_steps(power: i32, scale: f64) -> f64 {
    const POINTS: usize = 600;
    let rule = gauss(POINTS);
    let density = |from: f64, to: f64| {
        let bell = |gap: f64| (-0.5 * scale * gap * gap).exp();
        (bell(to - from) + bell(to + from)) * (0.5 * scale / std::f64::consts::PI).sqrt()
    };
    // The mean solves (1 − kernel) mean = 1. The chain comes back near zero from everywhere, so
    // the matrix is close to a singular one, and it is solved by elimination with pivots.
    let mut rows: Vec<Vec<f64>> = rule
        .iter()
        .enumerate()
        .map(|(i, (x, _))| {
            let from = x.powi(power);
            let entry = |(j, (y, w)): (usize, &(f64, f64))| f64::from(u8::from(i == j)) - density(from, *y) * w;
            rule.iter().enumerate().map(entry).chain([1.0]).collect()
        })
        .collect();
    for k in 0..POINTS {
        let pivot = (k..POINTS)
            .max_by(|&i, &j| rows[i][k].abs().total_cmp(&rows[j][k].abs()))
            .unwrap_or(k);
        rows.swap(k, pivot);
        let (upper, lower) = rows.split_at_mut(k + 1);
        let head = &upper[k];
        for row in lower {
            let factor = row[k] / head[k];
            for (x, y) in row[k..].iter_mut().zip(&head[k..]) {
                *x -= factor * y;
            }
        }
    }
    let mut mean = vec![0.0; POINTS];
    for k in (0..POINTS).rev() {
        let rest: f64 = (k + 1..POINTS).map(|j| rows[k][j] * mean[j]).sum();
        mean[k] = (rows[k][POINTS] - rest) / rows[k][k];
    }
    let first: f64 = rule.iter().zip(&mean).map(|((x, w), m)| density(0.0, *x) * w * m).sum();
    (1.0 + first).ln()
}

/// The number of steps of the iteration if every step had a tensor of its own.
fn steps_with_fresh_noise(dimension: usize, gamma: f64, seed: u64) -> f64 {
    let mut rng = Rng::new(SEED + 77_000_000 + 100_000 * dimension as u64 + seed);
    let d = dimension as f64;
    let (mut signal, mut steps) = (0.0, 0);
    loop {
        let position: f64 = signal + rng.normal();
        let square = position * position / (position * position + chi_squared(dimension - 1, &mut rng));
        if square >= 0.25 {
            return f64::from(steps);
        }
        signal = gamma * d * square;
        steps += 1;
    }
}

/// The number of steps of the iteration on one random tensor of order three.
fn steps_of_iteration(dimension: usize, gamma: f64, seed: u64) -> f64 {
    let mut rng = Rng::new(SEED + 100_000 * dimension as u64 + seed);
    let noise: Vec<f32> = (0..dimension.pow(3)).map(|_| rng.normal() as f32).collect();
    let mut state = vec![0.0; dimension];
    rng.sphere(&mut state, 1.0);
    let strength = gamma * dimension as f64;
    let mut steps = 0;
    // The planted direction is the first axis.
    while state[0].abs() < 0.5 {
        let narrow: Vec<f32> = state.iter().map(|x| *x as f32).collect();
        let mut next: Vec<f64> = noise
            .chunks_exact(dimension * dimension)
            .map(|slice| {
                let rows = slice.chunks_exact(dimension).zip(&narrow);
                rows.map(|(row, x)| x * row.iter().zip(&narrow).map(|(w, y)| w * y).sum::<f32>())
                    .sum::<f32>() as f64
            })
            .collect();
        next[0] += strength * state[0] * state[0];
        let norm = next.iter().map(|x| x * x).sum::<f64>().sqrt();
        next.iter_mut().for_each(|x| *x /= norm);
        state = next;
        steps += 1;
    }
    f64::from(steps)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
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
    for (order, kicks, expected) in [(3, 1, 0.5), (3, 2, 0.375), (3, 20, 0.3179), (4, 20, 0.4242), (5, 20, 0.4601)] {
        add(
            format!("*κ* = {order}: least cost of a path with at most {kicks} kicks"),
            least_cost(order - 1, kicks),
            expected,
            0.0001,
        );
    }
    let slopes = [(3, 30.0, 0.314), (3, 50.0, 0.316), (4, 30.0, 0.434)];
    let logs = each(6, |i| {
        let (order, scale, _) = slopes[i as usize / 2];
        log_mean_steps(order - 1, scale + 10.0 * (i % 2) as f64)
    });
    for ((order, scale, expected), pair) in slopes.into_iter().zip(logs.chunks_exact(2)) {
        add(
            format!(
                "scalar chain, *κ* = {order}: slope of the log of the mean number of steps between *Λ* = {scale} and {}",
                scale + 10.0
            ),
            (pair[1] - pair[0]) / 10.0,
            expected,
            0.003,
        );
    }
    for (dimension, gamma, tensor, chain) in [
        (40, 0.5, 19.0, 19.0),
        (40, 0.4, 40.0, 40.0),
        (80, 0.4, 40.0, 40.0),
        (80, 0.35, 80.0, 80.0),
    ] {
        let real = mean(&each(400, |seed| steps_of_iteration(dimension, gamma, seed)));
        let scalar = mean(&each(20000, |seed| steps_with_fresh_noise(dimension, gamma, seed)));
        add(
            format!("one tensor, *d* = {dimension}, *γ* = {gamma}: mean number of steps"),
            real,
            tensor,
            0.12 * tensor,
        );
        add(
            format!("a new tensor in every step, *d* = {dimension}, *γ* = {gamma}: mean number of steps"),
            scalar,
            chain,
            0.03 * chain,
        );
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_kick_costs_one_half() {
        assert_eq!(least_cost(2, 1), 0.5);
    }

    #[test]
    fn the_gauss_rule_integrates_a_square() {
        let sum: f64 = gauss(12).iter().map(|(x, w)| w * x * x).sum();
        assert!((sum - 1.0 / 3.0).abs() < 1e-12);
    }
}
