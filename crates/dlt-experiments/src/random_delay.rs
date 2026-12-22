//! One neuron that learns another by online SGD from a random start, compared with the one curve
//! that leaves the uninformative point of the closed equation for its overlaps.

use std::f64::consts::PI;

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

const SEED: u64 = 2612;

/// The standard deviation of the label noise.
const NOISE: f64 = 0.3;

/// The absolute inner product with the teacher at which a run has learned.
const LEVEL: f64 = 0.5;

/// The step of the integration of the closed equation, in steps of SGD per input dimension.
const PART: f64 = 0.2;

/// How many times per unit of time a run is compared with the curve.
const LOOKS: usize = 8;

pub static EXPERIMENT: Experiment = Experiment {
    id: "random-delay-of-learning",
    title: "Runs of online SGD from random weights against one curve with a random delay",
    method: "A neuron *g*(*w*·*x*) with *g*(*z*) = 1 − exp(−*z*²/2) learns the neuron *g*(*v*·*x*), where *v* has \
             length one, by SGD on half the squared error, with a fresh standard Gaussian input at every step, \
             Gaussian label noise of standard deviation 0.3 and the learning rate 1/*d*. The weights start as \
             independent Gaussian variables with variance 1/*d*. The simulation follows the squared length \
             *q* of *w* and its inner product *s* with *v*. For Gaussian inputs they are a Markov chain whose law \
             needs only two projections of the input and an independent chi-squared variable for the rest \
             of its length, so the runs are exact and do not store the weights. A run has learned when |*s*| reaches 0.5. \
             The unit of time is *d* steps. The closed equation is integrated by the fourth-order \
             Runge–Kutta method with steps of 0.2, and its Gaussian means are sums over a grid with the \
             distance 0.5 between −6 and 6 in both variables. The curve that leaves the uninformative point is the solution \
             from the overlap 0.0001 at this point. The predicted learning times are Eq. (4) of the \
             theorem, with the variance of Eq. (3). They are compared with 1000 runs for *d* = 64 and 256 \
             and 400 runs for 1024. The distance of a run from the curve is the largest, over eight times per \
             unit of time until 15 units after the run has learned, of the root of the summed squares of the entries \
             of the difference of the two overlap matrices, after the curve has been shifted in time to learn when the \
             run does, and after the deviation of the solution without overlap from the uninformative point, which \
             is not shifted, has been added to it, as in Eq. (1) of the theorem. It is averaged over the same runs, and over 20 runs for *d* = 4096. \
             The closed equation is also started from the overlaps of the weights of single runs, 100 for *d* = 64 \
             and 100 for 1024. Ten more runs for each of *d* = 64, 256 and 1024 last for 300*d* steps.",
    file: file!(),
    run,
};

/// The activation of the student and of the teacher.
fn activation(z: f64) -> f64 {
    1.0 - (-0.5 * z * z).exp()
}

/// Its derivative at a point at which it has the given value.
fn derivative(z: f64, value: f64) -> f64 {
    z * (1.0 - value)
}

/// The squared length of the student and its inner product with the teacher, which has length one.
type Overlaps = [f64; 2];

/// Calls `f` with the points and weights of a grid for two independent standard normal variables.
/// It has only the half of the points that is left if two opposite ones count as one: the
/// functions here have the same value at both.
fn grid(mut f: impl FnMut(f64, f64, f64)) {
    const REACH: i32 = 12;
    const CELL: f64 = 0.5;
    for i in 0..=REACH {
        let share = if i == 0 { 1.0 } else { 2.0 } * CELL * CELL / (2.0 * PI);
        for j in -REACH..=REACH {
            let (a, b) = (i as f64 * CELL, j as f64 * CELL);
            f(a, b, share * (-0.5 * (a * a + b * b)).exp());
        }
    }
}

/// The velocity of the overlaps in the closed equation.
fn drift([length, inner]: Overlaps) -> Overlaps {
    let rest = (length - inner * inner).max(0.0).sqrt();
    let mut sum = [0.0; 2];
    grid(|s, u, weight| {
        let z = inner * s + rest * u;
        let value = activation(z);
        let (slope, error) = (derivative(z, value), value - activation(s));
        sum[0] += weight * ((error * error + NOISE * NOISE) * slope * slope - 2.0 * error * slope * z);
        sum[1] -= weight * error * slope * s;
    });
    sum
}

/// The solution of the closed equation at the times that are multiples of `PART`.
fn solution(start: Overlaps, time: f64) -> Vec<Overlaps> {
    let mut path = vec![start];
    for _ in 0..(time / PART).round() as usize {
        let now = path[path.len() - 1];
        let ahead = |slope: Overlaps, by: f64| [now[0] + by * slope[0], now[1] + by * slope[1]];
        let a = drift(now);
        let b = drift(ahead(a, 0.5 * PART));
        let c = drift(ahead(b, 0.5 * PART));
        let d = drift(ahead(c, PART));
        path.push([0, 1].map(|k| now[k] + PART / 6.0 * (a[k] + 2.0 * b[k] + 2.0 * c[k] + d[k])));
    }
    path
}

/// The value of a solution at a time, which is held at its last value after its end.
fn at(path: &[Overlaps], time: f64) -> Overlaps {
    let place = (time / PART).max(0.0);
    let part = (place as usize).min(path.len() - 2);
    let rest = (place - part as f64).min(1.0);
    [0, 1].map(|k| (1.0 - rest) * path[part][k] + rest * path[part + 1][k])
}

/// The first time at which the inner product of a solution reaches the level.
fn reaches(path: &[Overlaps]) -> f64 {
    let after = path.iter().position(|p| p[1].abs() >= LEVEL).expect("the solution learns");
    let (a, b) = (path[after - 1][1].abs(), path[after][1].abs());
    PART * (after as f64 - (b - LEVEL) / (b - a))
}

/// What the closed equation says about the start without overlap and about the way from there.
struct Theory {
    /// The solution without overlap, from length one.
    idle: Vec<Overlaps>,
    /// Its limit, the uninformative point.
    point: Overlaps,
    /// The rate at which an overlap grows there.
    rate: f64,
    /// The curve that leaves the point, from the overlap `SMALL` on.
    curve: Vec<Overlaps>,
    /// The time at which the curve has the level, if its overlap is e to the rate times the time
    /// long before.
    crossing: f64,
    /// The standard deviations of the two parts of the amplitude, from the start and from the noise.
    parts: [f64; 2],
}

/// The overlap at which the curve starts.
const SMALL: f64 = 1e-4;

/// The growth rate of a small overlap if the squared length is `length`.
fn growth(length: f64) -> f64 {
    const TINY: f64 = 1e-5;
    drift([length, TINY])[1] / TINY
}

impl Theory {
    fn new() -> Theory {
        let idle = solution([1.0, 0.0], 80.0);
        let point = idle[idle.len() - 1];
        let rate = growth(point[0]);
        let curve = solution([point[0], SMALL], 110.0);
        // The overlap of a run grows by e to the integral of the growth rate along the idle
        // solution. The noise of the step at a time grows from then on.
        let mut exponent = 0.0f64;
        let (mut noise, mut last) = (0.0, None);
        for p in &idle {
            let now = growth(p[0]);
            let mut variance = 0.0;
            grid(|s, u, weight| {
                let z = p[0].sqrt() * u;
                let value = activation(z);
                let (slope, error) = (derivative(z, value), value - activation(s));
                variance += weight * (error * error + NOISE * NOISE) * slope * slope * s * s;
            });
            if let Some((before, value)) = last {
                exponent += 0.5 * PART * (now + before);
                let next = variance * (-2.0 * exponent).exp();
                noise += 0.5 * PART * (value + next);
                last = Some((now, next));
            } else {
                last = Some((now, variance));
            }
        }
        let gain = (exponent - rate * PART * (idle.len() - 1) as f64).exp();
        Theory {
            crossing: reaches(&curve) + SMALL.ln() / rate,
            idle,
            point,
            rate,
            curve,
            parts: [gain, gain * noise.sqrt()],
        }
    }

    /// The overlaps at a time after the start, in a run that reaches the level at the given time.
    fn at(&self, time: f64, hit: f64) -> Overlaps {
        let idle = at(&self.idle, time);
        let along = time - hit + self.crossing - SMALL.ln() / self.rate;
        let curve = if along >= 0.0 {
            at(&self.curve, along)
        } else {
            [self.point[0], SMALL * (self.rate * along).exp()]
        };
        [0, 1].map(|k| idle[k] - self.point[k] + curve[k])
    }
}

/// A variable with the chi-squared distribution, by the method of Marsaglia and Tsang.
pub(crate) fn chi_squared(degrees: usize, rng: &mut Rng) -> f64 {
    let d = 0.5 * degrees as f64 - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = rng.normal();
        let v = (1.0 + c * x).powi(3);
        let u = 1.0 - rng.uniform();
        // The first test is a quick one that implies the second.
        if v > 0.0 && (u < 1.0 - 0.0331 * x.powi(4) || u.ln() < 0.5 * x * x + d - d * v + d * v.ln()) {
            return 2.0 * d * v;
        }
    }
}

/// The overlaps of a run, whose law for Gaussian inputs does not need the weights themselves.
struct Run {
    dimension: usize,
    now: Overlaps,
}

impl Run {
    fn new(dimension: usize, rng: &mut Rng) -> Run {
        let inner = rng.normal() / (dimension as f64).sqrt();
        let length = inner * inner + chi_squared(dimension - 1, rng) / dimension as f64;
        Run {
            dimension,
            now: [length, inner],
        }
    }

    fn step(&mut self, rng: &mut Rng) {
        let [length, inner] = self.now;
        let (s, u) = (rng.normal(), rng.normal());
        let z = inner * s + (length - inner * inner).max(0.0).sqrt() * u;
        let value = activation(z);
        let error = value - activation(s) - NOISE * rng.normal();
        let square = s * s + u * u + chi_squared(self.dimension - 2, rng);
        let by = error * derivative(z, value) / self.dimension as f64;
        self.now = [length - 2.0 * by * z + by * by * square, inner - by * s];
    }
}

fn distance(a: Overlaps, b: Overlaps) -> f64 {
    ((a[0] - b[0]).powi(2) + 2.0 * (a[1] - b[1]).powi(2)).sqrt()
}

/// The growth rate at the uninformative point by Eq. (2) of the theorem.
fn formula(length: f64) -> f64 {
    let (mut curvature, mut signal, mut cost) = (0.0, 0.0, 0.0);
    grid(|s, u, weight| {
        let z = length.sqrt() * u;
        let value = activation(z);
        let (slope, error) = (derivative(z, value), value - activation(s));
        curvature += weight * (1.0 - z * z) * (1.0 - value);
        signal += weight * (s * s - 1.0) * activation(s);
        cost += weight * (error * error + NOISE * NOISE) * slope * slope;
    });
    curvature * signal - cost / (2.0 * length)
}

/// The mean of |log|1 + r c|| for a variable c with the Cauchy distribution.
fn mean_log_of_ratio(r: f64) -> f64 {
    const POINTS: usize = 100_000;
    (0..POINTS)
        .map(|i| {
            let angle = PI * ((i as f64 + 0.5) / POINTS as f64 - 0.5);
            (1.0 + r * angle.tan()).abs().ln().abs() / POINTS as f64
        })
        .sum()
}

/// What a run did until some time after it learned.
struct Record {
    /// The overlaps of the weights before the first step.
    first: Overlaps,
    /// The time at which the run learned.
    hit: f64,
    /// The largest distance from the curve that learns at the same time.
    off: f64,
}

/// Runs SGD until it has learned and `rest` units of time more, or until the time `least` if that is later.
fn record(theory: &Theory, dimension: usize, seed: u32, rest: f64, least: f64) -> Record {
    let mut rng = Rng::new(SEED + 10_000 * dimension as u64 + u64::from(seed));
    let mut sgd = Run::new(dimension, &mut rng);
    let first = sgd.now;
    let (mut hit, mut seen, mut step) = (None, vec![first], 0);
    let time = |step: usize| step as f64 / dimension as f64;
    while hit.is_none_or(|hit| time(step) < least.max(hit + rest)) {
        sgd.step(&mut rng);
        step += 1;
        if hit.is_none() && sgd.now[1].abs() >= LEVEL {
            hit = Some(time(step));
        }
        if step % (dimension / LOOKS) == 0 {
            seen.push(sgd.now);
        }
    }
    let hit = hit.expect("the loop ends after the run has learned");
    let off = seen
        .iter()
        .enumerate()
        .map(|(look, now)| distance([now[0], now[1].abs()], theory.at(look as f64 / LOOKS as f64, hit)))
        .fold(0.0, f64::max);
    Record { first, hit, off }
}

fn mean(values: impl ExactSizeIterator<Item = f64>) -> f64 {
    let count = values.len() as f64;
    values.sum::<f64>() / count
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
    let theory = Theory::new();
    let [start, noise] = theory.parts;
    let amplitude = start.hypot(noise);
    let spread = PI / (8f64.sqrt() * theory.rate);
    // The mean of the logarithm of the absolute value of a standard normal variable.
    let log_mean = -0.5 * (0.577_215_664_901_532_9 + 2f64.ln());
    let delay = theory.crossing - (amplitude.ln() + log_mean) / theory.rate;
    add("squared length at the uninformative point".into(), theory.point[0], 0.521, 0.001);
    add("growth rate μ there, from the closed equation".into(), theory.rate, 0.154, 0.001);
    add("growth rate μ there, from Eq. (2)".into(), formula(theory.point[0]), 0.154, 0.001);
    let around = |by: f64| drift([theory.point[0] + by, 0.0])[0];
    let calm = (around(-1e-4) - around(1e-4)) / 2e-4;
    add("rate at which the squared length comes to rest there".into(), calm, 0.184, 0.001);
    add(
        "share of the random start in the variance of Ξ".into(),
        (start / amplitude).powi(2),
        0.773,
        0.001,
    );
    add("predicted mean of the learning time minus log *d* / 2μ".into(), delay, 4.33, 0.01);
    add("predicted standard deviation of the learning time".into(), spread, 7.21, 0.01);

    let mut close = Vec::new();
    let mut own = Vec::new();
    let sizes = [
        (64, 1000, 3.72, 7.50, [0.297, 0.518, 0.755]),
        (256, 1000, 4.22, 7.53, [0.256, 0.523, 0.746]),
        (1024, 400, 4.29, 7.86, [0.275, 0.525, 0.757]),
    ];
    for (d, runs, averages, spreads, shares) in sizes {
        let records: Vec<Record> = (0u32..runs).map(|seed| record(&theory, d, seed, 15.0, 0.0)).collect();
        close.push((d, mean(records.iter().map(|r| r.off)) * (d as f64).sqrt()));
        let shift = (d as f64).ln() / (2.0 * theory.rate);
        let average = mean(records.iter().map(|r| r.hit));
        add(
            format!("*d* = {d}: mean of the learning time minus log *d* / 2μ"),
            average - shift,
            averages,
            0.03,
        );
        add(
            format!("*d* = {d}: standard deviation of the learning time"),
            mean(records.iter().map(|r| (r.hit - average).powi(2))).sqrt(),
            spreads,
            0.03,
        );
        // The values that the absolute value of a standard normal variable exceeds with these
        // probabilities.
        let quarters = [("a quarter", 1.150_349f64), ("half", 0.674_490), ("three quarters", 0.318_639)];
        for ((part, size), expected) in quarters.into_iter().zip(shares) {
            let time = shift + theory.crossing - (amplitude * size).ln() / theory.rate;
            add(
                format!("*d* = {d}: share of the runs that have learned when {part} of them should have"),
                mean(records.iter().map(|r| f64::from(r.hit <= time))),
                expected,
                0.005,
            );
        }
        if d != 256 {
            let miss = |r: &Record| (reaches(&solution([r.first[0], r.first[1].abs()], 100.0)) - r.hit).abs();
            own.push((d, mean(records[..100].iter().map(miss))));
        }
    }
    let largest = (0u32..20).map(|seed| record(&theory, 4096, seed, 15.0, 0.0).off);
    close.push((4096, mean(largest) * 64.0));
    for ((d, off), expected) in close.into_iter().zip([1.94, 2.01, 2.07, 2.07]) {
        add(
            format!("*d* = {d}: distance of a run from the shifted curve, times √*d*"),
            off,
            expected,
            0.02,
        );
    }
    for (d, expected) in [(64, 2.00), (256, 2.08), (1024, 2.16)] {
        let off = (0u32..10).map(|seed| record(&theory, d, 5000 + seed, 0.0, 300.0).off);
        add(
            format!("*d* = {d}: the same distance over 300*d* steps, times √*d*"),
            mean(off) * (d as f64).sqrt(),
            expected,
            0.02,
        );
    }
    add(
        "predicted mean error of the learning time if the closed equation starts from the run's own overlaps".into(),
        mean_log_of_ratio(noise / start) / theory.rate,
        4.97,
        0.01,
    );
    for ((d, miss), expected) in own.into_iter().zip([5.93, 4.54]) {
        add(format!("*d* = {d}: mean of this error"), miss, expected, 0.03);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chi_squared_variable_has_its_mean_and_variance() {
        const DRAWS: usize = 200_000;
        for degrees in [3, 62] {
            let mut rng = Rng::new(1);
            let draws: Vec<f64> = (0..DRAWS).map(|_| chi_squared(degrees, &mut rng)).collect();
            let average = mean(draws.iter().copied());
            let variance = mean(draws.iter().map(|x| (x - average).powi(2)));
            let degrees = degrees as f64;
            assert!((average / degrees - 1.0).abs() < 0.01, "{average}");
            assert!((variance / (2.0 * degrees) - 1.0).abs() < 0.03, "{variance}");
        }
    }

    /// The chain of the overlaps has the law of the overlaps of SGD on the weights themselves.
    #[test]
    fn the_overlaps_behave_like_those_of_the_weights() {
        const D: usize = 16;
        const STEPS: usize = 10 * D;
        const RUNS: u64 = 40_000;
        let mut sums = [[0.0; 4]; 2];
        for seed in 0..RUNS {
            let mut rng = Rng::new(seed);
            let mut w: Vec<f64> = (0..D).map(|_| rng.normal() / (D as f64).sqrt()).collect();
            for _ in 0..STEPS {
                let x: Vec<f64> = (0..D).map(|_| rng.normal()).collect();
                let z: f64 = w.iter().zip(&x).map(|(w, x)| w * x).sum();
                let value = activation(z);
                let by = (value - activation(x[0]) - NOISE * rng.normal()) * derivative(z, value) / D as f64;
                w.iter_mut().zip(&x).for_each(|(w, x)| *w -= by * x);
            }
            let mut rng = Rng::new(RUNS + seed);
            let mut chain = Run::new(D, &mut rng);
            (0..STEPS).for_each(|_| chain.step(&mut rng));
            let length: f64 = w.iter().map(|w| w * w).sum();
            for (sum, [q, s]) in sums.iter_mut().zip([[length, w[0]], chain.now]) {
                for (sum, value) in sum.iter_mut().zip([q, q * q, s * s, s.powi(4)]) {
                    *sum += value / RUNS as f64;
                }
            }
        }
        for (weights, chain) in sums[0].iter().zip(&sums[1]) {
            assert!((weights / chain - 1.0).abs() < 0.05, "{sums:?}");
        }
    }

    #[test]
    fn the_formula_gives_the_growth_rate_of_the_closed_equation() {
        let theory = Theory::new();
        assert!((formula(theory.point[0]) - theory.rate).abs() < 1e-6);
    }

    /// The shifted curve solves the closed equation once the first solution has come to rest.
    #[test]
    fn the_curve_has_the_level_at_the_time_that_is_asked_for() {
        let theory = Theory::new();
        assert!((theory.at(90.0, 90.0)[1] - LEVEL).abs() < 1e-3);
        assert!(theory.at(90.0, 130.0)[1] < 0.01);
    }
}
