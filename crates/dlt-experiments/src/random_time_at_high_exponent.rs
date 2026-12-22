//! The learning time of one neuron at information exponent three against the explosion time of the
//! limit diffusion.

use dlt_figures::rng::Rng;

use crate::random_delay::chi_squared;
use crate::search_by_width::{each, label, signal, slope};
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 5519;

pub static EXPERIMENT: Experiment = Experiment {
    id: "random-time-at-high-exponent",
    title: "The learning time of one neuron at information exponent three against its predicted law",
    method: "One-pass spherical SGD on the correlation loss for one neuron. The label is the sign of *t* times the sign \
             of |*t*| − √(2 log 2) for the coordinate *t* of the input along the hidden direction, which has information \
             exponent 3. The derivative of the activation is the sign of |*h*| − 0.6745. The learning rate is \
             *d*^(−3/2). The overlap with the hidden direction is a Markov chain that is simulated exactly, in \
             4000 runs in dimension 25 and 1500 runs in dimension 100. The learning time is the number of steps until the overlap is ½. The predicted times \
             are those before which a quarter, half and three quarters of the solutions of the limit diffusion \
             have exploded, times *d*². They come from the backward equation of the diffusion, solved on \
             a grid up to 400. A run reaches the overlap ½ earlier than the diffusion explodes, by a time of the \
             order *d*^(−1/2), so the shares in the two dimensions are also extrapolated.",
    file: file!(),
    run,
};

/// The times before which these shares of the solutions have exploded, for the drift
/// *a* *ξ*² − *ξ*/2 and unit noise.
fn explosion_times(shares: [f64; 3]) -> [f64; 3] {
    const CELLS: usize = 4000;
    const STEP: f64 = 0.002;
    let (low, high) = (-7f64, 400f64);
    let grid: Vec<f64> = (0..=CELLS)
        .map(|i| (low.asinh() + (high.asinh() - low.asinh()) * i as f64 / CELLS as f64).sinh())
        .collect();
    let gaps: Vec<f64> = grid.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let bernoulli = |v: f64| if v.abs() < 1e-9 { 1.0 - 0.5 * v } else { v / v.exp_m1() };
    // The rates of a jump up and down of the chain on the grid that stands for the diffusion.
    let mut jumps = vec![(0.0, 0.0); CELLS];
    for i in 0..CELLS {
        let middle = 0.5 * (grid[i] + grid[i + 1]);
        let pull = (signal() * middle * middle - 0.5 * middle) * gaps[i] / 0.5;
        let width = |i: usize| 0.5 * (if i == 0 { 0.0 } else { gaps[i - 1] } + gaps.get(i).copied().unwrap_or(0.0));
        jumps[i].0 = 0.5 / (width(i) * gaps[i]) * bernoulli(-pull);
        if i + 1 < CELLS {
            jumps[i + 1].1 = 0.5 / (width(i + 1) * gaps[i]) * bernoulli(pull);
        }
    }
    let mut gone = vec![0.0; CELLS + 1];
    gone[CELLS] = 1.0;
    let exploded = |gone: &[f64]| -> f64 {
        let part = |i: usize| (-0.5 * grid[i] * grid[i]).exp() / (2.0 * std::f64::consts::PI).sqrt() * gone[i];
        (0..CELLS).map(|i| 0.5 * gaps[i] * (part(i) + part(i + 1))).sum()
    };
    let mut times = [0.0; 3];
    let (mut upper, mut right) = (vec![0.0; CELLS], vec![0.0; CELLS]);
    let (mut before, mut time, mut next) = (0.0, 0.0, 0);
    while next < 3 {
        for i in 0..CELLS {
            let (up, down) = jumps[i];
            let (above, known) = if i == 0 { (0.0, 0.0) } else { (upper[i - 1], right[i - 1]) };
            let pivot = 1.0 + STEP * (up + down) + STEP * down * -above;
            upper[i] = STEP * up / pivot;
            right[i] = (gone[i] + STEP * down * known) / pivot;
        }
        for i in (0..CELLS).rev() {
            gone[i] = right[i] + upper[i] * gone[i + 1];
        }
        time += STEP;
        let share = exploded(&gone);
        while next < 3 && share >= shares[next] {
            times[next] = time - STEP * (share - shares[next]) / (share - before);
            next += 1;
        }
        before = share;
    }
    times
}

/// The number of steps until the overlap of one neuron with the hidden direction is one half.
fn learning_time(dimension: usize, seed: u64) -> u64 {
    let d = dimension as f64;
    let rate = d.powf(-1.5);
    let mut rng = Rng::new(SEED + 1_000_000 * dimension as u64 + seed);
    let along = rng.normal();
    let mut s = along / (along * along + chi_squared(dimension - 1, &mut rng)).sqrt();
    let mut steps = 0;
    while s < 0.5 {
        let (h, across) = (rng.normal(), rng.normal());
        let t = s * h + (1.0 - s * s).sqrt() * across;
        let rest = across * across + chi_squared(dimension - 2, &mut rng);
        s = (s + rate * label(t) * slope(h) * (t - h * s)) / (1.0 + rate * rate * rest).sqrt();
        steps += 1;
    }
    steps
}

fn run() -> Vec<Finding> {
    let shares = [("a quarter", 0.25), ("half", 0.5), ("three quarters", 0.75)];
    let times = explosion_times(shares.map(|(_, share)| share));
    let mut found = Vec::new();
    for ((part, _), (time, expected)) in shares.into_iter().zip(times.into_iter().zip([3.63, 7.0, 12.67])) {
        found.push(Finding {
            name: format!("limit diffusion: the time before which {part} of the solutions have exploded"),
            value: time,
            expected: Expected::Near {
                value: expected,
                within: 0.03,
            },
        });
    }
    let settings = [(25, 4000, [0.36, 0.58, 0.79], 0.03), (100, 1500, [0.30, 0.54, 0.77], 0.04)];
    let measured = settings.map(|(dimension, runs, expected, within)| {
        let steps = each(runs, |seed| learning_time(dimension, seed));
        let learned = times.map(|time| {
            let limit = time * (dimension * dimension) as f64;
            steps.iter().filter(|steps| **steps as f64 <= limit).count() as f64 / runs as f64
        });
        for (((part, _), value), expected) in shares.into_iter().zip(learned).zip(expected) {
            found.push(Finding {
                name: format!("*d* = {dimension}: share of the runs that have learned when {part} of them should have"),
                value,
                expected: Expected::Near { value: expected, within },
            });
        }
        learned
    });
    for (i, (part, share)) in shares.into_iter().enumerate() {
        found.push(Finding {
            name: format!("the same for {part}, extrapolated to infinite dimension with an error of the order *d*^(−1/2)"),
            value: 2.0 * measured[1][i] - measured[0][i],
            expected: Expected::Near {
                value: share,
                within: 0.08,
            },
        });
    }
    found
}
