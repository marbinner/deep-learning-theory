//! One-pass SGD with many neurons that search for one hidden direction in parallel, at the sample
//! size and with the learning-rate schedule that the sharp law predicts.

use std::f64::consts::PI;

use dlt_figures::rng::Rng;

use crate::random_delay::chi_squared;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 3307;
const DIMENSION: usize = 100;

pub static EXPERIMENT: Experiment = Experiment {
    id: "search-by-width",
    title: "Neurons that search in parallel, at the predicted sample size",
    method: "First the limit equation of one neuron, d*z* = (*c* *z*^(*κ*−1) − *c*²*z*/2) d*τ* + *c* d*W*/√*Λ* from a \
             Gaussian start of variance 1/*Λ*, with the predicted schedule *c*(*τ*) over the predicted time. Its \
             backward equation is solved on a grid with exponentially fitted differences, which gives the probability \
             of reaching *z* = 40. By the law this probability is exp(−*Λ*) up to a factor that is \
             subexponential in *Λ*. For a constant learning rate the least number of examples comes from the \
             cheapest path of the same equation, minimized over the rate. Then networks of *m* neurons in dimension 100, trained by one-pass \
             spherical SGD on the correlation loss, all neurons on the same examples. The label is the sign of *t* times \
             the sign of |*t*| − √(2 log 2) for the coordinate *t* of the input along the hidden direction, which has \
             information exponent 3. The derivative of the activation is the sign of |*h*| − 0.6745. The number of \
             examples is the predicted one, and the schedule is the predicted one, with a rate of \
             at most 1/√*d*, and at most 0.3*a*/*d* in the last three fifths of the run. A run succeeds \
             when some neuron ends with an overlap above ½ with the hidden direction. The predicted share of \
             successes is that of *m* independent neurons, each with examples of its own, from exact simulations of the \
             overlap of single neurons.",
    file: file!(),
    run,
};

/// The threshold at which the label changes sign, and the median of the absolute value of a
/// standard Gaussian variable.
const FLIP: f64 = 1.177_410_022_515_474_7;
const MEDIAN: f64 = 0.674_489_750_196_081_7;

fn density(t: f64) -> f64 {
    (-0.5 * t * t).exp() / (2.0 * PI).sqrt()
}

/// The strength of the signal: three times the product of the third Hermite coefficients of the
/// label and the activation.
pub fn signal() -> f64 {
    let label = 2.0 * density(0.0) * FLIP * FLIP / 6f64.sqrt();
    let activation = 4.0 * MEDIAN * density(MEDIAN) / 6f64.sqrt();
    3.0 * label * activation
}

/// The least time of the limit equation with unit signal and unit noise.
fn least_time(exponent: i32) -> f64 {
    let k = f64::from(exponent - 1);
    let gamma = PI / (2.0 * k * (PI / k).sin());
    2.0 * (k - 1.0).powf(k - 1.0) / k.powf(k) * gamma.powf(k)
}

/// The predicted schedule: the shares of the time at which it is tabulated, and the learning rate
/// times the root of the number of steps and of the dimension.
struct Schedule {
    shares: Vec<f64>,
    rates: Vec<f64>,
}

impl Schedule {
    fn new(exponent: i32) -> Schedule {
        let n = 2 * exponent - 2;
        // The integrand in the logarithm of the position on the path.
        let part = |x: f64| ((f64::from(n) + 2.0) * x).exp() / (1.0 + (f64::from(n) * x).exp()).powi(2);
        let (low, high, cells) = (-9.0, 14.0, 23_000);
        let h = (high - low) / f64::from(cells);
        let mut total = part(low) / f64::from(n + 2);
        let mut table = vec![(low, total)];
        for i in 0..cells {
            let x = low + h * f64::from(i);
            total += h / 6.0 * (part(x) + 4.0 * part(x + 0.5 * h) + part(x + h));
            table.push((x + h, total));
        }
        let end = total + part(high) / f64::from(n - 2);
        let scale = (2.0 * end).sqrt();
        let rate = |x: f64| scale * (1.0 + (f64::from(n) * x).exp()) / (f64::from(exponent) * x).exp();
        Schedule {
            shares: table.iter().map(|(_, sum)| sum / end).collect(),
            rates: table.iter().map(|(x, _)| rate(*x)).collect(),
        }
    }

    fn at(&self, share: f64) -> f64 {
        let i = self.shares.partition_point(|s| *s < share).clamp(1, self.shares.len() - 1);
        let (left, right) = (self.shares[i - 1], self.shares[i]);
        let part = ((share - left) / (right - left)).clamp(0.0, 1.0);
        self.rates[i - 1] + part * (self.rates[i] - self.rates[i - 1])
    }
}

/// Minus the logarithm of the probability that one neuron of the limit equation gets away within
/// the least time, divided by the logarithm of the number of neurons.
fn cost_of_one_neuron(exponent: i32, log_width: f64, cells: usize, steps: usize) -> f64 {
    let horizon = least_time(exponent);
    let schedule = Schedule::new(exponent);
    // A grid that is fine near the start and coarse far away.
    let (low, high) = (-2.5f64, 40f64);
    let grid: Vec<f64> = (0..=cells)
        .map(|i| {
            let (from, to) = ((2.0 * low).asinh(), (2.0 * high).asinh());
            0.5 * (from + (to - from) * i as f64 / cells as f64).sinh()
        })
        .collect();
    let gaps: Vec<f64> = grid.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let bernoulli = |v: f64| if v.abs() < 1e-9 { 1.0 - 0.5 * v } else { v / v.exp_m1() };
    let mut reach = vec![0.0; cells + 1];
    reach[cells] = 1.0;
    let clock = |j: usize| {
        let q = j as f64 / steps as f64;
        horizon * (q - 0.98 * (2.0 * PI * q).sin() / (2.0 * PI))
    };
    let (mut upper, mut right) = (vec![0.0; cells + 1], vec![0.0; cells + 1]);
    for j in (1..=steps).rev() {
        let (before, after) = (clock(j - 1), clock(j));
        let step = after - before;
        let rate = (schedule.at(0.5 * (before + after) / horizon) / horizon.sqrt()).min(60.0);
        let spread = 0.5 * rate * rate / log_width;
        // Implicit steps next to the end, where the target is sharp, and Crank-Nicolson steps before.
        let implicit = if steps - j < 4 { 1.0 } else { 0.5 };
        let (mut down, mut above) = (0.0, 0.0);
        for i in 0..cells {
            let middle = 0.5 * (grid[i] + grid[i + 1]);
            let drift = rate * middle.powi(exponent - 1) - 0.5 * rate * rate * middle;
            let pull = drift * gaps[i] / spread;
            let width = if i == 0 { 0.5 * gaps[0] } else { 0.5 * (gaps[i - 1] + gaps[i]) };
            let up = spread / (width * gaps[i]) * bernoulli(-pull);
            let left = if i == 0 { 0.0 } else { reach[i - 1] };
            let known = reach[i] + (1.0 - implicit) * step * (up * (reach[i + 1] - reach[i]) + down * (left - reach[i]));
            // One sweep of the elimination.
            let (a, b, c) = (-implicit * step * down, 1.0 + implicit * step * (up + down), -implicit * step * up);
            let pivot = b - a * above;
            upper[i] = c / pivot;
            right[i] = (known - a * if i == 0 { 0.0 } else { right[i - 1] }) / pivot;
            above = upper[i];
            let next = 0.5 * (gaps[i] + gaps.get(i + 1).copied().unwrap_or(gaps[i]));
            down = spread / (next * gaps[i]) * bernoulli(pull);
        }
        for i in (0..cells).rev() {
            reach[i] = (right[i] - upper[i] * reach[i + 1]).max(0.0);
        }
    }
    let start: f64 = (0..=cells)
        .map(|i| {
            let left = if i == 0 { 0.0 } else { gaps[i - 1] };
            let width = 0.5 * (left + gaps.get(i).copied().unwrap_or(0.0));
            width * log_width.sqrt() * density(grid[i] * log_width.sqrt()) * reach[i]
        })
        .sum();
    -start.ln() / log_width
}

/// The examples that the best constant learning rate needs, in units of the least number: the least
/// time at which the cost of the cheapest path to infinity is one. With the energy one, the slope *p*
/// of the cost along the path solves *D* *p* + *c*²*p*²/2 = 1 for the drift *D*, and the path starts
/// where *p* = *z*.
fn best_constant_rate(exponent: i32) -> f64 {
    let time = |rate: f64| {
        let start = rate.powf(-1.0 / f64::from(exponent));
        let part = |x: f64| {
            let z = start * x.exp();
            let drift = rate * z.powi(exponent - 1) - 0.5 * rate * rate * z;
            let speed = (drift * drift + 2.0 * rate * rate).sqrt();
            let slope = 2.0 / (drift + speed);
            (z / speed, 0.5 * rate * rate * slope * slope * z / speed)
        };
        let (cells, h) = (6000, 0.005);
        let (mut total, mut cost) = (0.0, 0.5 * start * start);
        for i in 0..=cells {
            let weight = h / 3.0 * if i == 0 || i == cells { 1.0 } else { 2.0 + 2.0 * f64::from(i % 2) };
            let (one, two) = part(h * f64::from(i));
            total += weight * one;
            cost += weight * two;
        }
        // The cost of a path is proportional to its time to the power -1/(exponent - 2).
        total * cost.powi(exponent - 2)
    };
    let golden = 0.5 * (5f64.sqrt() - 1.0);
    let (mut low, mut high) = (-1f64, 3f64);
    while high - low > 1e-5 {
        let (a, b) = (high - golden * (high - low), low + golden * (high - low));
        if time(a.exp()) < time(b.exp()) {
            high = b;
        } else {
            low = a;
        }
    }
    time((0.5 * (low + high)).exp()) / least_time(exponent)
}

pub fn label(t: f64) -> f64 {
    if (t.abs() > FLIP) == (t > 0.0) { 1.0 } else { -1.0 }
}

pub fn slope(h: f64) -> f64 {
    if h.abs() > MEDIAN { 1.0 } else { -1.0 }
}

/// The learning rates of a run of so many steps.
fn rates(schedule: &Schedule, steps: usize) -> Vec<f64> {
    let d = DIMENSION as f64;
    (0..steps)
        .map(|k| {
            let share = (k as f64 + 0.5) / steps as f64;
            let cap = if share > 0.4 { 0.3 * signal() / d } else { 1.0 / d.sqrt() };
            (schedule.at(share) / (steps as f64 * d).sqrt()).min(cap)
        })
        .collect()
}

/// Trains one network. Says whether a neuron found the direction, and whether the neuron with the
/// largest final overlap had the largest overlap at the start too.
fn network(width: usize, rates: &[f64], seed: u64) -> (bool, bool) {
    let mut rng = Rng::new(seed);
    let mut weights: Vec<[f64; DIMENSION]> = (0..width)
        .map(|_| {
            let mut w = [0.0; DIMENSION];
            w.iter_mut().for_each(|w| *w = rng.normal());
            let length = w.iter().map(|w| w * w).sum::<f64>().sqrt();
            w.map(|w| w / length)
        })
        .collect();
    let best = |weights: &[[f64; DIMENSION]]| {
        let overlaps = weights.iter().map(|w| w[0]).enumerate();
        overlaps.fold((0, f64::NEG_INFINITY), |best, next| if next.1 > best.1 { next } else { best })
    };
    let first = best(&weights).0;
    let mut x = [0.0; DIMENSION];
    for rate in rates {
        x.iter_mut().for_each(|x| *x = rng.normal());
        let square: f64 = x.iter().map(|x| x * x).sum();
        let y = label(x[0]);
        for w in &mut weights {
            let h: f64 = w.iter().zip(&x).map(|(w, x)| w * x).sum();
            let step = rate * y * slope(h);
            let shrink = 1.0 / (1.0 + rate * rate * (square - h * h)).sqrt();
            let (keep, take) = ((1.0 - step * h) * shrink, step * shrink);
            w.iter_mut().zip(&x).for_each(|(w, x)| *w = keep * *w + take * x);
        }
    }
    let (last, overlap) = best(&weights);
    (overlap > 0.5, last == first)
}

/// Whether one neuron with examples of its own finds the direction, by its overlap alone.
fn alone(rates: &[f64], rng: &mut Rng) -> bool {
    let along = rng.normal();
    let mut s = along / (along * along + chi_squared(DIMENSION - 1, rng)).sqrt();
    for rate in rates {
        let (h, across) = (rng.normal(), rng.normal());
        let t = s * h + (1.0 - s * s).sqrt() * across;
        let step = rate * label(t) * slope(h);
        let rest = across * across + chi_squared(DIMENSION - 2, rng);
        s = (s + step * (t - h * s)) / (1.0 + rate * rate * rest).sqrt();
    }
    s > 0.5
}

/// Runs a function for each seed, on four threads, and returns the results in the order of the seeds.
pub fn each<T: Send>(count: u64, one: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let one = &one;
    let mut parts: Vec<Vec<T>> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..4)
            .map(|part| scope.spawn(move || (part..count).step_by(4).map(one).collect()))
            .collect();
        threads.into_iter().map(|thread| thread.join().unwrap()).collect()
    });
    let mut parts: Vec<_> = parts.iter_mut().map(|part| part.drain(..)).collect();
    (0..count as usize).filter_map(|i| parts[i % 4].next()).collect()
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
    let costs = [(3, 40.0), (3, 160.0), (4, 40.0), (4, 160.0)];
    let values = each(4, |i| cost_of_one_neuron(costs[i as usize].0, costs[i as usize].1, 5000, 1200));
    for ((exponent, log_width), value) in costs.into_iter().zip(values) {
        add(
            format!("limit equation, *κ* = {exponent}, *Λ* = {log_width}: −log of the probability over *Λ*"),
            value,
            1.0,
            0.1,
        );
    }
    for exponent in 3..=5 {
        add(
            format!("limit equation, *κ* = {exponent}: examples for the best constant learning rate over the least number"),
            best_constant_rate(exponent),
            1.16,
            0.01,
        );
    }
    let schedule = Schedule::new(3);
    let d = DIMENSION as f64;
    for (width, runs, singles, success, best_start) in [(30, 300, 10_000, 0.33, 0.05), (300, 100, 30_000, 0.58, 0.03)] {
        let steps = (least_time(3) / signal().powi(2) * d * d / (width as f64).ln()) as usize;
        let rates = rates(&schedule, steps);
        // Every setting has random numbers of its own.
        let setting = SEED + 1_000_000 * width as u64;
        let results = each(runs, |seed| network(width, &rates, setting + seed));
        let wins = results.iter().filter(|(found, _)| *found).count() as f64;
        let same = results.iter().filter(|(found, same)| *found && *same).count() as f64;
        let lucky = each(singles / 100, |part| {
            let mut rng = Rng::new(setting + 500_000 + part);
            (0..100).filter(|_| alone(&rates, &mut rng)).count()
        });
        let chance = lucky.into_iter().sum::<usize>() as f64 / singles as f64;
        let share = wins / runs as f64;
        // Three standard errors of a share.
        let within = 3.0 * (success * (1.0 - success) / runs as f64).sqrt();
        add(
            format!("*m* = {width}, {steps} examples: share of successful runs"),
            share,
            success,
            within,
        );
        add(
            format!("*m* = {width}, {steps} examples: share for as many independent neurons"),
            1.0 - (1.0 - chance).powi(width as i32),
            success,
            0.03,
        );
        add(
            format!("*m* = {width}: share of the winners that had the largest overlap at the start"),
            same / wins,
            best_start,
            0.08,
        );
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signal_and_the_least_time_are_those_of_the_formulas() {
        // Three times the product of the coefficients, by a sum over a fine grid.
        let hermite = |x: f64| (x.powi(3) - 3.0 * x) / 6f64.sqrt();
        let mean = |f: &dyn Fn(f64) -> f64| {
            (0..160_000)
                .map(|i| -8.0 + (f64::from(i) + 0.5) * 1e-4)
                .map(|x| 1e-4 * density(x) * f(x))
                .sum::<f64>()
        };
        let teacher = mean(&|x| label(x) * hermite(x));
        // The coefficient of the activation, from its derivative and the polynomial of degree two.
        let student = mean(&|x| slope(x) * (x * x - 1.0)) / 6f64.sqrt();
        assert!((3.0 * teacher * student - signal()).abs() < 1e-4);
        assert!(mean(&|x| label(x) * x).abs() < 1e-4);
        assert!((least_time(3) - PI * PI / 32.0).abs() < 1e-12);
    }

    #[test]
    fn the_schedule_has_the_closed_form_at_exponent_three() {
        let schedule = Schedule::new(3);
        for angle in [0.4f64, 0.8, 1.2] {
            let share = (2.0 * angle - (2.0 * angle).sin()) / PI;
            let rate = 0.5 * PI.sqrt() / (angle.sin().powi(3) * angle.cos()).sqrt();
            assert!((schedule.at(share) - rate).abs() < 1e-3 * rate);
        }
    }
}
