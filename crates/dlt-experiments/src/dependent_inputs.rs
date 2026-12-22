//! One neuron that learns another by online SGD on inputs whose coordinates depend on one another,
//! compared with the closed equation of its overlaps.

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

const SEED: u64 = 2608;

/// The time, in steps per input dimension, that every run covers, and the steps of the closed
/// equation in it.
const TIME: usize = 6;
const PARTS: usize = 180;

/// The squared lengths per dimension of the inputs that have two lengths, both equally likely.
const LENGTHS: [f64; 2] = [0.4, 1.6];

/// The squared size of the first half of the coordinates of the inputs whose halves differ, both
/// equally likely. The second half has two minus it.
const HALVES: [f64; 2] = [0.05, 1.95];

/// The squared size of the coordinates in a block, for the inputs whose coordinates share their
/// size in blocks, both equally likely, and the number of coordinates in a block.
const BLOCKS: [f64; 2] = [0.1, 1.9];
const BLOCK: usize = 8;

pub static EXPERIMENT: Experiment = Experiment {
    id: "dependent-inputs-closure",
    title: "Overlaps of online SGD on inputs with dependent coordinates against their closed equation",
    method: "A neuron tanh(*w*·*x*) learns the neuron tanh(*v*·*x*) by SGD on half the squared error, with a \
             fresh input at every step and the learning rate 1/*d*, for 6*d* steps. All coordinates of *v* are \
             1/√*d*. The spread-out start has the coordinates ±1/√*d* with alternating signs, so it has \
             length one and no overlap with *v*. Four input laws, all with coordinates of variance one that are \
             uncorrelated and not independent. In the first the input is uniform in the ball of the ℓ1 norm: \
             independent exponential variables with random signs, divided by their sum with one more. In the \
             second all coordinates have the same size, with random signs, and the size squared is 0.4 or 1.6 for \
             the whole input, each with probability one half. In the third the signs are random and the size \
             squared is 0.1 or 1.9 with equal probability, the same within each block of 8 coordinates and \
             independent between blocks. There the signs of the start alternate between blocks. The overlaps are the squared length of *w* and its inner \
             product with *v*. The closed equation is integrated by the fourth-order Runge–Kutta method \
             with 180 steps, and its Gaussian means are sums over a grid of 41 by 41 points with the distance 0.35. \
             The distance of a run from the equation is the largest over 16 times per unit of time of the \
             root of the summed squares of the entries of the difference of the two overlap matrices. It is averaged over 400 runs for \
             *d* = 64, 200 runs for 256, 30 runs for 1024 and 4 runs for 4096. The start on two coordinates has \
             the coordinates √2 and −√2 and otherwise zeros, and its inputs are random signs. It is compared \
             with the Gaussian equation from the same overlaps. In the fourth law the signs are random and the size squared is \
             *a* for the first half of the coordinates and 2 − *a* for the second, where *a* is 0.05 or 1.95 with \
             equal probability. They are run from the spread-out start and from one that is ±√(2/*d*) with \
             alternating signs on the first half and zero on the second, which has the same overlaps.",
    file: file!(),
    run,
};

/// The derivative of half the squared error of the student with respect to its projection `z`,
/// when the teacher sees `s`.
fn slope(z: f64, s: f64) -> f64 {
    let t = z.tanh();
    (t - s.tanh()) * (1.0 - t * t)
}

/// The squared length of the student and its inner product with the teacher.
type Overlaps = [f64; 2];

/// The velocity of the overlaps when the squared input length per dimension takes each of the
/// given values equally often.
fn drift([length, inner]: Overlaps, lengths: &[f64]) -> Overlaps {
    const REACH: i32 = 20;
    const CELL: f64 = 0.35;
    let rest = (length - inner * inner).max(0.0).sqrt();
    let mut sum = [0.0; 2];
    for &r in lengths {
        let scale = r.sqrt();
        let (mut total, mut part) = (0.0, [0.0; 2]);
        for i in -REACH..=REACH {
            let s = i as f64 * CELL;
            for j in -REACH..=REACH {
                let u = j as f64 * CELL;
                let weight = (-0.5 * (s * s + u * u)).exp();
                let z = scale * (inner * s + rest * u);
                let g = slope(z, scale * s);
                total += weight;
                part[0] += weight * (r * g * g - 2.0 * g * z);
                part[1] -= weight * g * scale * s;
            }
        }
        for k in 0..2 {
            sum[k] += part[k] / total / lengths.len() as f64;
        }
    }
    sum
}

/// The solution of the closed equation at `PARTS + 1` evenly spaced times.
fn solution(start: Overlaps, lengths: &[f64]) -> Vec<Overlaps> {
    let step = TIME as f64 / PARTS as f64;
    let mut path = vec![start];
    for part in 0..PARTS {
        let now = path[part];
        let ahead = |slope: Overlaps, by: f64| [now[0] + by * slope[0], now[1] + by * slope[1]];
        let a = drift(now, lengths);
        let b = drift(ahead(a, 0.5 * step), lengths);
        let c = drift(ahead(b, 0.5 * step), lengths);
        let d = drift(ahead(c, step), lengths);
        path.push([0, 1].map(|k| now[k] + step / 6.0 * (a[k] + 2.0 * b[k] + 2.0 * c[k] + d[k])));
    }
    path
}

/// The root of the summed squares of the entries of the difference of two overlap matrices, in
/// which the inner product stands twice.
fn distance(a: Overlaps, b: Overlaps) -> f64 {
    ((a[0] - b[0]).powi(2) + 2.0 * (a[1] - b[1]).powi(2)).sqrt()
}

/// The inner product of the weights with the input and the sum of the input, added in eight lanes,
/// which a compiler can handle at once. The dimension is a multiple of eight.
fn projections(w: &[f64], x: &[f64]) -> (f64, f64) {
    let (mut inner, mut sum) = ([0.0; 8], [0.0; 8]);
    for (w, x) in w.chunks_exact(8).zip(x.chunks_exact(8)) {
        for lane in 0..8 {
            inner[lane] += w[lane] * x[lane];
            sum[lane] += x[lane];
        }
    }
    (inner.iter().sum(), sum.iter().sum())
}

#[derive(Clone, Copy, PartialEq)]
enum Inputs {
    /// Uniform in the ball of the l1 norm, scaled to coordinates of variance one.
    Ball,
    /// Random signs times the root of one of the given numbers.
    Signs(&'static [f64]),
    /// Random signs. The first half of the coordinates has the root of one of the given numbers as
    /// its size, and the second half the root of two minus this number.
    Halves(&'static [f64]),
    /// Random signs times the root of one of the given numbers, drawn anew for each block.
    Blocks(&'static [f64]),
}

/// One of the numbers, each as likely as the others.
fn pick(numbers: &[f64], rng: &mut Rng) -> f64 {
    numbers[((rng.uniform() * numbers.len() as f64) as usize).min(numbers.len() - 1)]
}

impl Inputs {
    fn draw(self, rng: &mut Rng, x: &mut [f64]) {
        let d = x.len();
        let scale = match self {
            Inputs::Ball => {
                let mut sum = -(1.0 - rng.uniform()).ln();
                for v in x.iter_mut() {
                    *v = -(1.0 - rng.uniform()).ln();
                    sum += *v;
                }
                (0.5 * ((d + 1) * (d + 2)) as f64).sqrt() / sum
            }
            Inputs::Signs(lengths) => {
                x.fill(1.0);
                pick(lengths, rng).sqrt()
            }
            Inputs::Halves(sizes) => {
                let size = pick(sizes, rng);
                let (first, second) = x.split_at_mut(d / 2);
                first.fill(size.sqrt());
                second.fill((2.0 - size).sqrt());
                1.0
            }
            Inputs::Blocks(sizes) => {
                for block in x.chunks_mut(BLOCK) {
                    block.fill(pick(sizes, rng).sqrt());
                }
                1.0
            }
        };
        for chunk in x.chunks_mut(32) {
            let signs = (rng.uniform() * 4294967296.0) as u64;
            for (bit, v) in chunk.iter_mut().enumerate() {
                *v = f64::from_bits((*v * scale).to_bits() ^ ((signs >> bit & 1) << 63));
            }
        }
    }
}

/// One run: its largest distance from each of the given solutions, and the largest value on the
/// way of the sum over the coordinates of the squared sum of the squares of the two weights.
fn train(inputs: Inputs, start: &[f64], solutions: &[&[Overlaps]], rng: &mut Rng) -> (Vec<f64>, f64) {
    let d = start.len();
    let teacher = 1.0 / (d as f64).sqrt();
    let (mut w, mut x) = (start.to_vec(), vec![0.0; d]);
    let (mut worst, mut spread) = (vec![0.0f64; solutions.len()], 0.0f64);
    for step in 1..=TIME * d {
        inputs.draw(rng, &mut x);
        let (z, s) = projections(&w, &x);
        let s = s * teacher;
        let by = slope(z, s) / d as f64;
        for (w, x) in w.iter_mut().zip(&x) {
            *w -= by * x;
        }
        if step % (d / 16) == 0 {
            let now = [w.iter().map(|w| w * w).sum(), w.iter().sum::<f64>() * teacher];
            let place = step as f64 / d as f64 * PARTS as f64 / TIME as f64;
            let part = (place as usize).min(PARTS - 1);
            let rest = place - part as f64;
            for (worst, path) in worst.iter_mut().zip(solutions) {
                let there = [0, 1].map(|k| (1.0 - rest) * path[part][k] + rest * path[part + 1][k]);
                *worst = worst.max(distance(now, there));
            }
            spread = spread.max(w.iter().map(|w| (w * w + teacher * teacher).powi(2)).sum());
        }
    }
    (worst, spread)
}

/// The start with coordinates of equal size and alternating signs.
fn spread_out(d: usize) -> Vec<f64> {
    (0..d).map(|j| if j % 2 == 0 { 1.0 } else { -1.0 } / (d as f64).sqrt()).collect()
}

/// The start whose signs alternate between blocks and not within them.
fn in_blocks(d: usize) -> Vec<f64> {
    (0..d).map(|j| [1.0, -1.0][j / BLOCK % 2] / (d as f64).sqrt()).collect()
}

/// The start with the same overlaps whose weights are on the first half of the coordinates.
fn on_one_half(d: usize) -> Vec<f64> {
    (0..d)
        .map(|j| {
            if j < d / 2 {
                [1.0, -1.0][j % 2] * (2.0 / d as f64).sqrt()
            } else {
                0.0
            }
        })
        .collect()
}

/// The mean over the runs of what `train` returns.
fn mean(inputs: Inputs, start: &[f64], solutions: &[&[Overlaps]]) -> (Vec<f64>, f64) {
    let runs = match start.len() {
        0..=64 => 400,
        65..=256 => 200,
        257..=1024 => 30,
        _ => 4,
    };
    let (mut worst, mut spread) = (vec![0.0; solutions.len()], 0.0f64);
    for run in 0..runs {
        let mut rng = Rng::new(SEED + 1000 * start.len() as u64 + run);
        let (one, wide) = train(inputs, start, solutions, &mut rng);
        for (sum, one) in worst.iter_mut().zip(one) {
            *sum += one / runs as f64;
        }
        spread = spread.max(wide);
    }
    (worst, spread)
}

fn run() -> Vec<Finding> {
    const SIZES: [usize; 3] = [64, 256, 1024];
    let mut found = Vec::new();
    let mut add = |name: String, value: f64, expected: f64, within: f64| {
        found.push(Finding {
            name,
            value,
            expected: Expected::Near { value: expected, within },
        });
    };
    let rate = |distance: f64, d: usize| distance * (d as f64).sqrt();
    let gaussian = solution([1.0, 0.0], &[1.0]);
    let lengths = solution([1.0, 0.0], &LENGTHS);
    let mut spread = 0.0f64;
    for (d, expected) in SIZES.into_iter().zip([1.17, 1.19, 1.15]) {
        let (worst, wide) = mean(Inputs::Ball, &spread_out(d), &[&gaussian]);
        spread = spread.max(wide * d as f64);
        let name = format!("ball of the ℓ1 norm, *d* = {d}: distance from the Gaussian equation times √*d*");
        add(name, rate(worst[0], d), expected, 0.02);
    }
    for (d, expected) in SIZES.into_iter().zip([1.22, 1.16, 1.20]) {
        let (worst, wide) = mean(Inputs::Blocks(&BLOCKS), &in_blocks(d), &[&gaussian]);
        spread = spread.max(wide * d as f64);
        let name = format!("sizes shared in blocks, *d* = {d}: distance from the Gaussian equation times √*d*");
        add(name, rate(worst[0], d), expected, 0.02);
    }
    let mut wrong = 0.0;
    for (d, expected) in SIZES.into_iter().zip([1.29, 1.33, 1.25]) {
        let (worst, wide) = mean(Inputs::Signs(&LENGTHS), &spread_out(d), &[&lengths, &gaussian]);
        spread = spread.max(wide * d as f64);
        let name = format!("two lengths, *d* = {d}: distance from the equation with this law of the length times √*d*");
        add(name, rate(worst[0], d), expected, 0.02);
        wrong = worst[1];
    }
    add(
        "two lengths, *d* = 1024: distance from the Gaussian equation".to_string(),
        wrong,
        0.073,
        0.001,
    );
    add(
        "largest distance between the two equations".to_string(),
        lengths.iter().zip(&gaussian).map(|(a, b)| distance(*a, *b)).fold(0.0, f64::max),
        0.063,
        0.001,
    );
    let far = solution([4.0, 0.0], &[1.0]);
    for (d, expected) in [256, 1024, 4096].into_iter().zip([0.79, 0.79, 0.78]) {
        let mut start = vec![0.0; d];
        (start[0], start[1]) = (2f64.sqrt(), -(2f64.sqrt()));
        let (worst, _) = mean(Inputs::Signs(&[1.0]), &start, &[&far]);
        let name = format!("start of length 2 on two coordinates, *d* = {d}: distance from the Gaussian equation");
        add(name, worst[0], expected, 0.01);
    }
    for (d, expected) in SIZES.into_iter().zip([0.20, 0.16, 0.15]) {
        let (worst, _) = mean(Inputs::Halves(&HALVES), &on_one_half(d), &[&gaussian]);
        let name = format!("two halves, start on one half, *d* = {d}: distance from the Gaussian equation");
        add(name, worst[0], expected, 0.01);
    }
    for (d, expected) in SIZES.into_iter().zip([1.18, 1.17, 1.24]) {
        let (worst, wide) = mean(Inputs::Halves(&HALVES), &spread_out(d), &[&gaussian]);
        spread = spread.max(wide * d as f64);
        let name = format!("two halves, start on all coordinates, *d* = {d}: the same distance times √*d*");
        add(name, rate(worst[0], d), expected, 0.02);
    }
    found.push(Finding {
        name: "largest sum over the coordinates of (*w*² + *v*²)², times *d*, in all runs from starts on all \
               coordinates; it is 4 at the start"
            .to_string(),
        value: spread,
        expected: Expected::AtMost(10.0),
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_have_uncorrelated_coordinates_of_variance_one() {
        let mut rng = Rng::new(1);
        for inputs in [
            Inputs::Ball,
            Inputs::Signs(&LENGTHS),
            Inputs::Halves(&HALVES),
            Inputs::Blocks(&BLOCKS),
        ] {
            let mut x = [0.0; 8];
            let mut second = [[0.0; 8]; 8];
            const DRAWS: usize = 200_000;
            for _ in 0..DRAWS {
                inputs.draw(&mut rng, &mut x);
                for i in 0..8 {
                    for j in 0..8 {
                        second[i][j] += x[i] * x[j] / DRAWS as f64;
                    }
                }
            }
            for (i, row) in second.iter().enumerate() {
                for (j, value) in row.iter().enumerate() {
                    let expected = if i == j { 1.0 } else { 0.0 };
                    assert!((value - expected).abs() < 0.02, "{i} {j}: {value}");
                }
            }
        }
    }

    #[test]
    fn a_step_changes_the_overlaps_by_the_drift_on_average() {
        // With one direction left over and Gaussian inputs the drift is exact for every dimension,
        // so the mean change of many single steps has to agree with it.
        let (d, inner, length) = (4usize, 0.3f64, 0.8f64);
        let rest = (length - inner * inner).sqrt();
        let w = [inner, rest, 0.0, 0.0];
        let mut rng = Rng::new(2);
        let mut change = [0.0; 2];
        const DRAWS: usize = 2_000_000;
        for _ in 0..DRAWS {
            let x: [f64; 4] = std::array::from_fn(|_| rng.normal());
            let z = w[0] * x[0] + w[1] * x[1];
            let g = slope(z, x[0]);
            // The squared length of the input is replaced by its mean, as in the limit.
            change[0] += (g * g - 2.0 * g * z) / DRAWS as f64;
            change[1] -= g * x[0] / DRAWS as f64;
        }
        let expected = drift([length, inner], &[1.0]);
        assert!(d == w.len() && distance(change, expected) < 3e-3, "{change:?} {expected:?}");
    }

    #[test]
    fn a_solution_does_not_depend_on_the_order_of_the_lengths() {
        let a = solution([1.0, 0.0], &[0.4, 1.6]);
        let b = solution([1.0, 0.0], &[1.6, 0.4]);
        assert!(a.iter().zip(&b).all(|(a, b)| distance(*a, *b) < 1e-12));
    }
}
