//! Online SGD on fresh noisy copies of a planted matrix from a random start, compared with the
//! explicit law of the time at which it finds the matrix.

use dlt_figures::rng::Rng;

use crate::random_delay::chi_squared;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 2206;

/// The signal-to-noise ratio of one copy.
const SIGNAL: f64 = 2.0;

/// How many times per unit of time a run is compared with its curve.
const LOOKS: usize = 32;

/// The runs of each setting. Their seeds are apart from those of the next setting.
const RUNS: u32 = 10_000;

pub static EXPERIMENT: Experiment = Experiment {
    id: "planted-matrix-delay",
    title: "The time at which online SGD finds a planted matrix against its predicted law",
    method: "SGD with the learning rate *c*/*d* on the squared error between *ww*ᵀ and fresh copies of the matrix \
             2*vv*ᵀ with a unit vector *v*, each with new independent standard Gaussian noise in every entry. \
             The weights start as independent Gaussian variables with variance 1/*d*. The simulation follows \
             the overlap *s* of *w* with *v* and the squared length *r* of the rest of *w*. They are a Markov \
             chain, because the noise enters through one Gaussian vector whose covariance matrix is 8 times the \
             sum of |*w*|² times the identity and *ww*ᵀ. So a step \
             needs three Gaussian variables and one chi-squared variable for the other *d* − 2 coordinates, \
             and the runs are exact. A run has found the matrix when *s*² is half of its final value 2 − *c*. \
             There are 10,000 runs for each of *c* = 1 and 0.5 and each of *d* = 64, 256 and 1024. The predicted \
             times are those before which a quarter, half and three quarters of the runs find the \
             matrix by the theorem. The distance of a run from the predicted curve is the largest value of \
             ((*s* − *s*′)² + (*r* − *r*′)²)^½ over 32 times per unit of the time (steps times learning rate), \
             until one unit after the run has found the matrix. The curve is the \
             formula of the theorem with the random number for which it finds the matrix when the run does: \
             *s*′ is shifted in time, and *r*′ is not. For *c* = 0.2, where the length comes to rest more slowly than the \
             overlap grows, only this distance is measured, in 400 runs for *d* = 256 and 4096 and 40 runs for \
             65,536.",
    file: file!(),
    run,
};

/// The overlap with the planted vector and the squared length of the rest of the weights.
struct Run {
    dimension: usize,
    rate: f64,
    overlap: f64,
    rest: f64,
}

impl Run {
    fn new(dimension: usize, constant: f64, rng: &mut Rng) -> Run {
        let d = dimension as f64;
        Run {
            dimension,
            rate: constant / d,
            overlap: rng.normal() / d.sqrt(),
            rest: chi_squared(dimension - 1, rng) / d,
        }
    }

    fn step(&mut self, rng: &mut Rng) {
        let Run {
            dimension,
            rate,
            overlap,
            rest,
        } = *self;
        let square = overlap * overlap + rest;
        let shared = rng.normal();
        let noise = rate * 8f64.sqrt();
        let along = (1.0 - 4.0 * rate * square) * rest.sqrt() + noise * (square.sqrt() * rng.normal() + rest.sqrt() * shared);
        self.overlap = overlap * (1.0 + 4.0 * rate * (SIGNAL - square)) + noise * (square.sqrt() * rng.normal() + overlap * shared);
        self.rest = along * along + noise * noise * square * chi_squared(dimension - 2, rng);
    }
}

/// The time at which a run finds the planted matrix, and its largest distance from the curve that
/// finds it at the same time.
fn record(dimension: usize, constant: f64, seed: u32) -> (f64, f64) {
    let gain = SIGNAL - constant;
    // Every setting has random numbers of its own.
    let setting = 1_000_000 * (100.0 * constant).round() as u64 + dimension as u64;
    let mut rng = Rng::new(SEED + 10_000 * setting + u64::from(seed));
    let mut sgd = Run::new(dimension, constant, &mut rng);
    let every = (dimension as f64 / constant) as usize / LOOKS;
    let time = |step: usize| step as f64 * constant / dimension as f64;
    let (mut hit, mut seen, mut step) = (None, vec![(0.0, sgd.overlap, sgd.rest)], 0);
    while hit.is_none_or(|hit| time(step) < hit + 1.0) {
        sgd.step(&mut rng);
        step += 1;
        if hit.is_none() && sgd.overlap.powi(2) >= 0.5 * gain {
            hit = Some(time(step));
        }
        if step % every == 0 {
            seen.push((time(step), sgd.overlap, sgd.rest));
        }
    }
    let hit = hit.expect("the loop ends after the run has found the matrix");
    let off = seen
        .into_iter()
        .map(|(time, overlap, rest)| {
            let curve = (gain / (1.0 + (-8.0 * gain * (time - hit)).exp())).sqrt();
            let idle = constant / (1.0 - (1.0 - constant) * (-8.0 * constant * time).exp());
            (overlap.abs() - curve).hypot(rest - idle)
        })
        .fold(0.0, f64::max);
    (hit, off)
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
    let expected = [
        (1.0, 64, [0.269, 0.484, 0.712], 5.00),
        (1.0, 256, [0.260, 0.487, 0.732], 4.77),
        (1.0, 1024, [0.247, 0.489, 0.740], 4.80),
        (0.5, 64, [0.278, 0.492, 0.733], 2.46),
        (0.5, 256, [0.262, 0.499, 0.739], 2.44),
        (0.5, 1024, [0.250, 0.496, 0.744], 2.45),
    ];
    for (c, d, shares, distance) in expected {
        let records: Vec<(f64, f64)> = (0..RUNS).map(|seed| record(d, c, seed)).collect();
        let gain = SIGNAL - c;
        let quarters = [("a quarter", 1.150_349f64), ("half", 0.674_490), ("three quarters", 0.318_639)];
        for ((part, size), share) in quarters.into_iter().zip(shares) {
            let time = (d as f64 * gain * gain / (c * SIGNAL * size * size)).ln() / (8.0 * gain);
            let measured = records.iter().filter(|(hit, _)| *hit <= time).count() as f64 / f64::from(RUNS);
            add(
                format!("*c* = {c}, *d* = {d}: share of the runs that are there when {part} of them should be"),
                measured,
                share,
                0.004,
            );
        }
        let off = records.iter().map(|(_, off)| off).sum::<f64>() / f64::from(RUNS);
        add(
            format!("*c* = {c}, *d* = {d}: mean distance of a run from its curve, times √*d*"),
            off * (d as f64).sqrt(),
            distance,
            0.02,
        );
    }
    for (d, runs, distance) in SLOW {
        let off = (0..runs).map(|seed| record(d, 0.2, seed).1).sum::<f64>() / f64::from(runs);
        add(
            format!("*c* = 0.2, *d* = {d}: mean distance of a run from its curve, times √*d*"),
            off * (d as f64).sqrt(),
            distance,
            0.02,
        );
    }
    found
}

/// The dimension, the number of runs and the expected distance times the root of the dimension
/// for a learning rate at which the length comes to rest slowly.
const SLOW: [(usize, u32, f64); 3] = [(256, 400, 1.80), (4096, 400, 2.88), (65_536, 40, 6.89)];

#[cfg(test)]
mod tests {
    use super::*;

    /// One step of the chain has the law of one step of SGD on the weights themselves.
    #[test]
    fn a_step_has_the_moments_of_a_step_on_the_matrix() {
        const D: usize = 6;
        const RUNS: u64 = 300_000;
        const RATE: f64 = 0.03;
        let start: [f64; D] = [0.5, 0.7, -0.2, 0.4, 0.1, -0.3];
        let mut sums = [[0.0; 5]; 2];
        for seed in 0..RUNS {
            let mut rng = Rng::new(seed);
            let square: f64 = start.iter().map(|w| w * w).sum();
            let mut force = [0.0; D];
            for i in 0..D {
                for j in 0..D {
                    let entry = rng.normal() + if i + j == 0 { SIGNAL } else { 0.0 };
                    force[i] += 2.0 * entry * start[j];
                    force[j] += 2.0 * entry * start[i];
                }
            }
            let next: Vec<f64> = (0..D).map(|i| start[i] + RATE * (force[i] - 4.0 * square * start[i])).collect();
            let weights = (next[0], next[1..].iter().map(|w| w * w).sum::<f64>());
            let mut chain = Run {
                dimension: D,
                rate: RATE,
                overlap: start[0],
                rest: square - start[0] * start[0],
            };
            chain.step(&mut rng);
            for (sum, (s, r)) in sums.iter_mut().zip([weights, (chain.overlap, chain.rest)]) {
                for (sum, value) in sum.iter_mut().zip([s, r, s * s, r * r, s * r]) {
                    *sum += value / RUNS as f64;
                }
            }
        }
        for (weights, chain) in sums[0].iter().zip(&sums[1]) {
            assert!((weights / chain - 1.0).abs() < 0.01, "{sums:?}");
        }
    }
}
