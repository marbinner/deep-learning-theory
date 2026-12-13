//! Gradient descent on a deep linear network of depth three from a small initialization, on a
//! matrix completion loss: the rank of the matrix it computes, the plateaus of its loss, and
//! whether the matrices at the plateaus depend on the random start as the initialization
//! shrinks, as Conjecture 3 of Jacot, Ged, Şimşek, Hongler and Gabriel says they should not.

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

/// The size of the square matrix to complete, its rank, and the share of entries observed.
const SIZE: usize = 10;
const RANK: usize = 3;
const OBSERVED: f64 = 0.8;
/// The singular values of the matrix to complete.
const SINGULAR: [f64; RANK] = [3.0, 2.0, 1.0];
/// The width of the hidden layers and the depth.
const WIDTH: usize = 10;
/// The learning rate of gradient descent, small enough to follow gradient flow.
const RATE: f64 = 0.05;
/// The seed of the matrix and of the observed entries, and the seeds of the starts.
const TASK_SEED: u64 = 2022;
const STARTS: [u64; 4] = [1, 2, 3, 4];
/// The scales of the initialization, largest first.
const SCALES: [f64; 3] = [0.01, 0.003, 0.001];
/// How far apart the matrices at a plateau may be, relative to their norm.
const SPREAD: f64 = 1e-4;
/// The networks of width 1 and 2 that the plateaus are compared with start at this scale, from
/// these seeds, and are trained for this long.
const NARROW_SCALE: f64 = 0.5;
const NARROW_STARTS: [u64; 2] = [10, 11];
const NARROW_LIMIT: f64 = 3000.0;

pub static EXPERIMENT: Experiment = Experiment {
    id: "saddle-to-saddle-deep-linear",
    title: "Saddle-to-saddle dynamics of a deep linear network of depth three on matrix completion",
    method: "The matrix to complete is 10 × 10, with singular values 3, 2 and 1 and singular vectors from \
             Gram-Schmidt on standard normal draws (seed 2022). Each entry is observed with probability 0.8, \
             which leaves 77 of the 100. The loss is half the sum of the squared errors on the observed \
             entries, as a function of the product of three weight matrices: a deep linear network of depth \
             three whose two hidden layers have 10 units. Every weight starts as a standard normal draw times \
             the scale *α*, for *α* = 0.01, 0.003 and 0.001 and the seeds 1 to 4. Gradient descent with \
             learning rate 0.05 runs until the loss is below 10⁻⁶ of its value at zero, or for at most \
             20/*α* + 400 units of time. Every 20 steps it records the norm of the gradient with respect to \
             all the weights and the singular values of the product, from the Jacobi method on its Gram \
             matrix. The rank is the number of singular values above 0.1. For each run and each rank *k* = 1 \
             and 2, the plateau of rank *k* is the recorded point of least gradient norm among those at which \
             the product has rank *k*. The findings: the largest rise of the rank from one recording to the \
             next, over the 12 runs; for *k* = 1 and 2, the spread of the plateau matrices, the largest \
             distance between those of two starts (Frobenius norm of the difference over the norm) at \
             *α* = 0.001, and the exponent of its fall from *α* = 0.01 to 0.001, the logarithm of the ratio \
             of the two spreads over the logarithm of 10; the largest distance, in the same relative norm, \
             from the plateau matrix of seed 1 at *α* = 0.001 to the product that a network of depth three \
             and width *k* reaches after 3000 units of time from starts of scale 0.5 (seeds 10 and 11); and \
             the largest relative error of the final product against the matrix to complete.",
    file: file!(),
    run,
};

/// A matrix of `rows` by `columns`, row by row.
#[derive(Clone, Debug)]
struct Matrix {
    rows: usize,
    columns: usize,
    entries: Vec<f64>,
}

impl Matrix {
    fn zeros(rows: usize, columns: usize) -> Matrix {
        Matrix {
            rows,
            columns,
            entries: vec![0.0; rows * columns],
        }
    }

    fn at(&self, i: usize, j: usize) -> f64 {
        self.entries[i * self.columns + j]
    }

    fn times(&self, other: &Matrix) -> Matrix {
        let mut out = Matrix::zeros(self.rows, other.columns);
        for i in 0..self.rows {
            for k in 0..self.columns {
                let a = self.at(i, k);
                for j in 0..other.columns {
                    out.entries[i * other.columns + j] += a * other.at(k, j);
                }
            }
        }
        out
    }

    fn transposed(&self) -> Matrix {
        let mut out = Matrix::zeros(self.columns, self.rows);
        for i in 0..self.rows {
            for j in 0..self.columns {
                out.entries[j * self.rows + i] = self.at(i, j);
            }
        }
        out
    }

    fn norm(&self) -> f64 {
        self.entries.iter().map(|a| a * a).sum::<f64>().sqrt()
    }
}

/// The eigenvalues of a symmetric matrix by the cyclic Jacobi method, largest first.
fn eigenvalues(matrix: &Matrix) -> Vec<f64> {
    let n = matrix.rows;
    let mut a = matrix.entries.clone();
    for _ in 0..50 {
        let off: f64 = (0..n)
            .flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j)))
            .map(|(i, j)| a[i * n + j] * a[i * n + j])
            .sum();
        if off < 1e-30 {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[p * n + q];
                if apq.abs() < 1e-300 {
                    continue;
                }
                let theta = (a[q * n + q] - a[p * n + p]) / (2.0 * apq);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let (akp, akq) = (a[k * n + p], a[k * n + q]);
                    a[k * n + p] = c * akp - s * akq;
                    a[k * n + q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p * n + k], a[q * n + k]);
                    a[p * n + k] = c * apk - s * aqk;
                    a[q * n + k] = s * apk + c * aqk;
                }
            }
        }
    }
    let mut values: Vec<f64> = (0..n).map(|i| a[i * n + i]).collect();
    values.sort_by(|x, y| y.total_cmp(x));
    values
}

/// The singular values of a matrix, largest first.
fn singular_values(matrix: &Matrix) -> Vec<f64> {
    eigenvalues(&matrix.transposed().times(matrix))
        .into_iter()
        .map(|v| v.max(0.0).sqrt())
        .collect()
}

/// An orthonormal set of `count` vectors of length `size`, by Gram-Schmidt on normal draws, as
/// the columns of a matrix.
fn orthonormal(rng: &mut Rng, size: usize, count: usize) -> Matrix {
    let mut columns: Vec<Vec<f64>> = Vec::new();
    while columns.len() < count {
        let mut v: Vec<f64> = (0..size).map(|_| rng.normal()).collect();
        for c in &columns {
            let along: f64 = v.iter().zip(c).map(|(a, b)| a * b).sum();
            for (x, y) in v.iter_mut().zip(c) {
                *x -= along * y;
            }
        }
        let length = v.iter().map(|a| a * a).sum::<f64>().sqrt();
        columns.push(v.into_iter().map(|a| a / length).collect());
    }
    let mut out = Matrix::zeros(size, count);
    for (j, c) in columns.iter().enumerate() {
        for (i, &a) in c.iter().enumerate() {
            out.entries[i * count + j] = a;
        }
    }
    out
}

/// The matrix to complete and the entries that are observed.
struct Task {
    target: Matrix,
    observed: Vec<bool>,
}

fn task() -> Task {
    let mut rng = Rng::new(TASK_SEED);
    let left = orthonormal(&mut rng, SIZE, RANK);
    let right = orthonormal(&mut rng, SIZE, RANK);
    let mut scaled = left.clone();
    for i in 0..SIZE {
        for (k, s) in SINGULAR.iter().enumerate() {
            scaled.entries[i * RANK + k] *= s;
        }
    }
    let target = scaled.times(&right.transposed());
    let observed = (0..SIZE * SIZE).map(|_| rng.uniform() < OBSERVED).collect();
    Task { target, observed }
}

impl Task {
    /// Half the sum of the squared errors on the observed entries, and its gradient with
    /// respect to the computed matrix.
    fn loss(&self, a: &Matrix) -> (f64, Matrix) {
        let mut gradient = Matrix::zeros(SIZE, SIZE);
        let mut total = 0.0;
        for k in 0..SIZE * SIZE {
            if self.observed[k] {
                let error = a.entries[k] - self.target.entries[k];
                total += 0.5 * error * error;
                gradient.entries[k] = error;
            }
        }
        (total, gradient)
    }
}

/// One measurement of a run.
#[derive(Clone, Debug)]
pub struct Point {
    /// The norm of the gradient with respect to all the weights.
    pub speed: f64,
    pub singular: Vec<f64>,
    a: Matrix,
}

/// Gradient descent on a network with hidden layers of `width` units, from the start of seed
/// `start` scaled by `scale`, until the loss is below `1e-6` of its value at zero or `limit`
/// units of time have passed. Measured every 20 steps.
fn train(task: &Task, width: usize, start: u64, scale: f64, limit: f64) -> Vec<Point> {
    let mut rng = Rng::new(start);
    let mut draw = |rows: usize, columns: usize| {
        let mut m = Matrix::zeros(rows, columns);
        for entry in &mut m.entries {
            *entry = scale * rng.normal();
        }
        m
    };
    let mut w1 = draw(width, SIZE);
    let mut w2 = draw(width, width);
    let mut w3 = draw(SIZE, width);
    let (first, _) = task.loss(&Matrix::zeros(SIZE, SIZE));
    let mut points = Vec::new();
    let steps = (limit / RATE) as usize;
    for step in 0..=steps {
        let w21 = w2.times(&w1);
        let a = w3.times(&w21);
        let (loss, g) = task.loss(&a);
        let w32 = w3.times(&w2);
        let g1 = w32.transposed().times(&g);
        let g2 = w3.transposed().times(&g).times(&w1.transposed());
        let g3 = g.times(&w21.transposed());
        if step % 20 == 0 {
            let speed = (g1.norm().powi(2) + g2.norm().powi(2) + g3.norm().powi(2)).sqrt();
            points.push(Point {
                speed,
                singular: singular_values(&a),
                a,
            });
            if loss < 1e-6 * first {
                break;
            }
        }
        for (w, g) in [(&mut w1, &g1), (&mut w2, &g2), (&mut w3, &g3)] {
            for (x, d) in w.entries.iter_mut().zip(&g.entries) {
                *x -= RATE * d;
            }
        }
    }
    points
}

/// The numerical rank: the number of singular values above this, a tenth of the smallest
/// singular value of the matrix to complete.
const THRESHOLD: f64 = 0.1;

/// For each rank below that of the matrix to complete, the measurement of least gradient norm
/// among those at which the computed matrix has that rank: where the run is closest to a
/// critical point while it has that rank. None if the run never has that rank.
fn plateaus(points: &[Point]) -> Vec<Option<&Point>> {
    (0..RANK)
        .map(|k| {
            points
                .iter()
                .filter(|p| p.singular.iter().filter(|&&s| s > THRESHOLD).count() == k)
                .min_by(|a, b| a.speed.total_cmp(&b.speed))
        })
        .collect()
}

/// The largest rise of the numerical rank from one measurement to the next.
fn largest_jump(points: &[Point]) -> usize {
    let rank = |p: &Point| p.singular.iter().filter(|&&s| s > THRESHOLD).count();
    points
        .windows(2)
        .map(|w| rank(&w[1]).saturating_sub(rank(&w[0])))
        .max()
        .unwrap_or(0)
}

fn distance(a: &Matrix, b: &Matrix) -> f64 {
    a.entries.iter().zip(&b.entries).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt()
}

/// How long a run of the wide network may last: long enough to pass every plateau.
fn limit(scale: f64) -> f64 {
    20.0 / scale + 400.0
}

/// The largest relative distance between the matrices of two runs at their plateau of rank `k`.
fn spread(runs: &[Vec<Point>], k: usize) -> f64 {
    let found: Vec<&Point> = runs.iter().filter_map(|run| plateaus(run)[k]).collect();
    if found.len() < runs.len() {
        return f64::NAN;
    }
    let mut largest: f64 = 0.0;
    for a in &found {
        for b in &found {
            largest = largest.max(distance(&a.a, &b.a) / a.a.norm());
        }
    }
    largest
}

fn run() -> Vec<Finding> {
    let task = task();
    let runs: Vec<Vec<Vec<Point>>> = SCALES
        .iter()
        .map(|&scale| {
            STARTS
                .iter()
                .map(|&start| train(&task, WIDTH, start, scale, limit(scale)))
                .collect()
        })
        .collect();
    let mut findings = vec![Finding {
        name: format!(
            "{} runs: largest rise of the rank from one measurement to the next",
            SCALES.len() * STARTS.len()
        ),
        value: runs.iter().flatten().map(|run| largest_jump(run)).max().unwrap_or(0) as f64,
        expected: Expected::AtMost(1.0),
    }];
    let smallest = SCALES.len() - 1;
    for k in 1..RANK {
        let (wide, small) = (spread(&runs[0], k), spread(&runs[smallest], k));
        findings.push(Finding {
            name: format!(
                "rank {k}: spread of the plateau matrices over the {} starts at *α* = {}",
                STARTS.len(),
                SCALES[smallest]
            ),
            value: small,
            expected: Expected::AtMost(SPREAD),
        });
        findings.push(Finding {
            name: format!(
                "rank {k}: exponent of the fall of the spread from *α* = {} to {}",
                SCALES[0], SCALES[smallest]
            ),
            value: (wide / small).ln() / (SCALES[0] / SCALES[smallest]).ln(),
            expected: Expected::Near { value: 3.0, within: 0.5 },
        });
        let plateau = plateaus(&runs[smallest][0])[k];
        let narrow = NARROW_STARTS
            .iter()
            .map(|&start| {
                let end = train(&task, k, start, NARROW_SCALE, NARROW_LIMIT).pop();
                match (plateau, end) {
                    (Some(p), Some(e)) => distance(&e.a, &p.a) / p.a.norm(),
                    _ => f64::NAN,
                }
            })
            .fold(f64::NEG_INFINITY, f64::max);
        findings.push(Finding {
            name: format!("rank {k}: distance from the plateau matrix to the matrix that networks of width {k} reach"),
            value: narrow,
            expected: Expected::AtMost(SPREAD),
        });
    }
    let error = runs
        .iter()
        .flatten()
        .map(|run| {
            run.last()
                .map_or(f64::NAN, |end| distance(&end.a, &task.target) / task.target.norm())
        })
        .fold(f64::NEG_INFINITY, f64::max);
    findings.push(Finding {
        name: "largest error of the completed matrix".to_string(),
        value: error,
        expected: Expected::AtMost(0.01),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_singular_values_of_the_matrix_to_complete_are_those_it_is_built_with() {
        let values = singular_values(&task().target);
        for (found, wanted) in values.iter().zip(SINGULAR) {
            assert!((found - wanted).abs() < 1e-9, "{found} against {wanted}");
        }
        assert!(values[RANK..].iter().all(|v| v.abs() < 1e-6), "{values:?}");
    }

    #[test]
    fn seventy_seven_entries_are_observed_as_the_method_says() {
        assert_eq!(task().observed.iter().filter(|&&o| o).count(), 77);
    }

    #[test]
    fn the_gradient_is_the_derivative_of_the_loss() {
        let task = task();
        let mut rng = Rng::new(7);
        let mut a = Matrix::zeros(SIZE, SIZE);
        for entry in &mut a.entries {
            *entry = rng.normal();
        }
        let (_, gradient) = task.loss(&a);
        for k in [0, 17, 55, 99] {
            let mut moved = a.clone();
            moved.entries[k] += 1e-6;
            let (up, _) = task.loss(&moved);
            moved.entries[k] -= 2e-6;
            let (down, _) = task.loss(&moved);
            assert!(((up - down) / 2e-6 - gradient.entries[k]).abs() < 1e-6, "entry {k}");
        }
    }
}
