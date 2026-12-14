//! The tetrahedron of condensation_orientations, with both layers trained by gradient flow.
//! A neuron's four parameters are its output weight and the three input weights, in that order.

use crate::condensation_orientations::{self as adam, SAME, SCALE, SEEDS, WIDTH};
use crate::{Expected, Experiment, Finding};
use dlt_figures::rng::Rng;

pub mod clouds;
pub mod competition;
pub mod geometry;
pub mod sequence;
pub mod width;

pub type Unit = [f64; 4];

pub fn gaussian(seed: u64, width: usize) -> Vec<Unit> {
    let mut rng = Rng::new(seed);
    (0..width).map(|_| std::array::from_fn(|_| rng.normal())).collect()
}

fn squared_norm(unit: &Unit) -> f64 {
    unit.iter().map(|x| x * x).sum()
}

/// Eight-point Gauss-Legendre quadrature of dy/y with y in [1, 1.5].
/// Use the same nodes and weights for each geometric panel and for the optional GPU sweep.
pub fn quadrature() -> [(f64, f64); 8] {
    let nodes = [
        (0.183_434_642_495_649_8, 0.362_683_783_378_362),
        (0.525_532_409_916_329, 0.313_706_645_877_887_3),
        (0.796_666_477_413_626_7, 0.222_381_034_453_374_5),
        (0.960_289_856_497_536_3, 0.101_228_536_290_376_3),
    ];
    std::array::from_fn(|i| {
        let (x, w) = nodes[i / 2];
        let y = 1.25 + if i % 2 == 0 { -0.25 } else { 0.25 } * x;
        (y, 0.25 * w / y)
    })
}

/// Remove the smallest square root from the growth-time integral by setting
/// u = y - d/4y, where d is the smallest difference of squared starting magnitudes.
/// Then du/sqrt(u²+d) = dy/y. This also resolves starts with a negative product
/// and nearly equal smallest entries, where most of the time elapses near u = 0.
pub fn integral(unit: Unit) -> [f64; 5] {
    let mut s = unit.map(f64::abs);
    s.sort_unstable_by(f64::total_cmp);
    assert!(s[0] > 0.0 && s[0] < s[1] && s[3].is_finite());
    let delta = |x: f64| (x - s[0]) * (x + s[0]);
    let start = if unit.iter().product::<f64>() < 0.0 { -s[0] } else { s[0] };
    [(s[1] + start) / 2.0, delta(s[1]) / 4.0, delta(s[2]), delta(s[3]), 1e8 * s[3]]
}

/// Predicted divergence time of one unit in the leading equation, in scaled time.
pub fn growth_time(unit: Unit) -> f64 {
    let [mut left, a, b, c, end] = integral(unit);
    let rule = quadrature();
    let mut sum = 0.0;
    // The omitted tail decays as 1/(2 end²).
    while left < end {
        for (node, weight) in rule {
            let y = left * node;
            let u = y - a / y;
            sum += weight / ((u * u + b) * (u * u + c)).sqrt();
        }
        left *= 1.5;
    }
    sum * 3f64.sqrt() / 2.0
}

/// Scaling all four parameters by r divides growth time by r². Choose the
/// common time to keep the sum of squared parameter norms fixed.
pub fn match_times(start: &[Unit], times: &[f64]) -> (Vec<Unit>, f64) {
    assert_eq!(start.len(), times.len());
    let common = start.iter().zip(times).map(|(u, t)| squared_norm(u) * t).sum::<f64>() / start.iter().map(squared_norm).sum::<f64>();
    let matched = start.iter().zip(times).map(|(u, t)| u.map(|x| x * (t / common).sqrt())).collect();
    (matched, common)
}

/// A control with the same directions and the same multiset of four-parameter norms.
pub fn shift_norms(units: &[Unit]) -> Vec<Unit> {
    let n = units.len();
    units
        .iter()
        .enumerate()
        .map(|(i, u)| {
            let scale = (squared_norm(&units[(i + n - 1) % n]) / squared_norm(u)).sqrt();
            u.map(|x| x * scale)
        })
        .collect()
}

/// Products with the four tetrahedral inputs. This matrix is symmetric in
/// the three hidden coordinates once the all-positive row is removed.
fn products([_, x, y, z]: Unit) -> Unit {
    [x + y + z, x - y - z, -x + y - z, -x - y + z].map(|v| v / 3f64.sqrt())
}

fn predictions(unit: Unit) -> Unit {
    products(unit).map(|z| unit[0] * adam::activation(z))
}

fn outputs(units: &[Unit]) -> Unit {
    let mut r = [0.; 4];
    for &u in units {
        let f = predictions(u);
        for i in 0..4 {
            r[i] += f[i];
        }
    }
    r
}

fn output(units: &[Unit]) -> f64 {
    outputs(units).iter().map(|r| r.abs()).fold(0., f64::max)
}

/// Negative gradient of half the mean squared loss with the current residuals.
fn velocity(u: Unit, residual: Unit) -> Unit {
    let mut da = 0.;
    let z = products(u);
    let [a, b, c, d] = std::array::from_fn(|i| {
        da -= residual[i] * adam::activation(z[i]) / 4.;
        -residual[i] * u[0] * adam::derivative(z[i]) / (4. * 3f64.sqrt())
    });
    [da, a + b - c - d, a - b + c - d, a - b - c + d]
}

/// Integrate the coupled system by modified midpoint steps, extrapolated
/// in the squared substep size. Reuse the scratch space across all steps.
struct Solver {
    previous: Vec<Unit>,
    current: Vec<Unit>,
    table: [Vec<Unit>; 5],
}

impl Solver {
    fn new(width: usize) -> Self {
        let zeros = || vec![[0.; 4]; width];
        Self {
            previous: zeros(),
            current: zeros(),
            table: std::array::from_fn(|_| zeros()),
        }
    }

    fn step(&mut self, start: &[Unit], dt: f64) -> &[Unit] {
        let first = outputs(start).map(|f| f - 1.);
        for row in 0..self.table.len() {
            let steps = 2 * (row + 1);
            let h = dt / steps as f64;
            self.previous.copy_from_slice(start);
            for (dst, &u) in self.current.iter_mut().zip(start) {
                let slope = velocity(u, first);
                *dst = std::array::from_fn(|i| u[i] + h * slope[i]);
            }
            for _ in 1..steps {
                let r = outputs(&self.current).map(|f| f - 1.);
                for (prev, &u) in self.previous.iter_mut().zip(&self.current) {
                    let slope = velocity(u, r);
                    for i in 0..4 {
                        prev[i] += 2. * h * slope[i];
                    }
                }
                std::mem::swap(&mut self.previous, &mut self.current);
            }
            let r = outputs(&self.current).map(|f| f - 1.);
            for ((dst, prev), &u) in self.table[row].iter_mut().zip(&self.previous).zip(&self.current) {
                let slope = velocity(u, r);
                *dst = std::array::from_fn(|i| 0.5 * (prev[i] + u[i] + h * slope[i]));
            }
            for col in (0..row).rev() {
                let ratio = (row + 1) as f64 / (col + 1) as f64;
                let (left, right) = self.table.split_at_mut(col + 1);
                for (old, new) in left[col].iter_mut().zip(&right[0]) {
                    for i in 0..4 {
                        old[i] = new[i] + (new[i] - old[i]) / (ratio * ratio - 1.);
                    }
                }
            }
        }
        &self.table[0]
    }
}

/// Advance to the first crossing of the output threshold. Since the leading
/// field is cubic, shorten the time step as the inverse squared weight size.
pub fn flow(start: &[Unit], scale: f64, threshold: f64, step: f64) -> (Vec<Unit>, f64) {
    let mut units: Vec<Unit> = start.iter().map(|u| u.map(|x| scale * x)).collect();
    assert!(output(&units) < threshold);
    let mut solver = Solver::new(units.len());
    let mut time = 0.;
    for _ in 0..10_000 {
        let largest = units.iter().flatten().map(|x| x.abs()).fold(0., f64::max);
        let dt = step / (largest * largest);
        let next = solver.step(&units, dt);
        if output(next) >= threshold {
            let (mut lo, mut hi) = (0., dt);
            for _ in 0..32 {
                let mid = 0.5 * (lo + hi);
                if output(solver.step(&units, mid)) >= threshold {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return (solver.step(&units, hi).to_vec(), (time + hi) * scale * scale);
        }
        units.copy_from_slice(next);
        time += dt;
    }
    panic!("gradient flow did not reach the output threshold")
}

/// Order the signed directions as the four inputs followed by their opposites.
fn direction(unit: Unit) -> (usize, f64) {
    let z = products(unit);
    let mut i = 0;
    for k in 1..4 {
        if z[k].abs() > z[i].abs() {
            i = k;
        }
    }
    let norm = unit[1..].iter().map(|x| x * x).sum::<f64>().sqrt();
    (if z[i] < 0. { i + 4 } else { i }, z[i].abs() / norm)
}

pub fn predicted_direction(unit: Unit) -> usize {
    let mut signs = unit.map(f64::signum);
    let k = (0..4).min_by(|&i, &j| unit[i].abs().total_cmp(&unit[j].abs())).unwrap();
    if signs.iter().product::<f64>() < 0. {
        signs[k] *= -1.;
    }
    direction(signs).0
}

pub struct Measurement {
    pub near: usize,
    pub occupied: usize,
    pub min_count: usize,
    pub leader: usize,
    pub share: f64,
    pub corner: usize,
    pub predicted: usize,
    pub output: f64,
}

/// Occupancy counts all neurons. The share instead weights each by the
/// Euclidean norm of its four predictions before any cancellation.
pub fn measure(start: &[Unit], units: &[Unit]) -> Measurement {
    assert_eq!(start.len(), units.len());
    let mut counts = [0usize; 8];
    let mut predicted = 0;
    let (mut largest, mut total, mut leader) = (0., 0., 0);
    for (j, &u) in units.iter().enumerate() {
        let (i, cosine) = direction(u);
        if cosine >= SAME {
            counts[i] += 1;
            predicted += usize::from(i == predicted_direction(start[j]));
        }
        let size = squared_norm(&predictions(u)).sqrt();
        if size > largest {
            leader = j;
            largest = size;
        }
        total += size;
    }
    assert!(total.is_finite() && total > 0.);
    Measurement {
        near: counts.iter().sum(),
        occupied: counts.iter().filter(|&&n| n as f64 >= adam::SHARE * units.len() as f64).count(),
        min_count: *counts.iter().min().unwrap(),
        leader,
        share: largest / total,
        corner: direction(units[leader]).0,
        predicted,
        output: output(units),
    }
}

/// Repeat the wiki's Adam training while retaining both layers for measuring contribution.
pub fn adam_weights(seed: u64) -> Vec<Unit> {
    adam::train(&adam::tetrahedron(), &[1.; 4], seed)
        .into_iter()
        .map(|u| u.try_into().unwrap())
        .collect()
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-growth-times",
    title: "Who contributes first on the tetrahedron under gradient flow",
    method: "The four unit vectors with entries ±1/√3 and positive coordinate product have label one. \
        A bias-free network sums 200 terms a z² tanh(z), with z the input weight dotted with the example. \
        For seeds 7, 1 and 2 draw four independent standard normals per unit, output weight first. \
        Compare this draw with two starts keeping each unit's direction. Multiply each unit by the square \
        root of its growth time divided by the mean growth time weighted by squared unit norms. For the \
        control, shift the resulting norms forward by one unit cyclically. Scale all starts by 0.001. \
        Train both layers by gradient flow on half the mean squared loss until any absolute output reaches \
        0.000001. Count units with cosine at least 0.99 to a vertex or its opposite. A direction needs \
        four units. The contribution of a unit is the norm of its four predictions divided by the sum of \
        these norms across units. Report the worst case over the three seeds for each comparison.",
    file: file!(),
    run,
};

pub const STEP: f64 = 0.08;

fn run() -> Vec<Finding> {
    let mut matched_min = WIDTH;
    let mut aligned_min = WIDTH;
    let mut other_max = 0;
    let mut matched_share = 0.0_f64;
    let mut other_share = 1.0_f64;
    let mut hits = 0;
    for seed in SEEDS {
        let start = gaussian(seed, WIDTH);
        let times: Vec<_> = start.iter().copied().map(growth_time).collect();
        let first = (0..WIDTH).min_by(|&i, &j| times[i].total_cmp(&times[j])).unwrap();
        let (matched, _) = match_times(&start, &times);
        let observe = |units: &[Unit]| {
            let (q, _) = flow(units, SCALE, SCALE * SCALE, STEP);
            measure(units, &q)
        };
        let original = observe(&start);
        let equal = observe(&matched);
        let shifted = observe(&shift_norms(&matched));
        matched_min = matched_min.min(equal.min_count);
        aligned_min = aligned_min.min(equal.predicted);
        matched_share = matched_share.max(equal.share);
        other_share = other_share.min(original.share).min(shifted.share);
        other_max = other_max.max(original.occupied).max(shifted.occupied);
        if original.leader == first && original.corner == predicted_direction(start[first]) {
            hits += 1;
        }
    }
    let finding = |name: &str, value, expected| Finding {
        name: name.into(),
        value,
        expected,
    };
    vec![
        finding(
            "Matched times, fewest units in any of the eight directions",
            matched_min as f64,
            Expected::AtLeast(17.),
        ),
        finding(
            "Matched times, fewest units within cosine 0.99 of their predicted direction",
            aligned_min as f64,
            Expected::AtLeast(200.),
        ),
        finding(
            "Matched times, largest single contribution in per cent",
            matched_share * 100.,
            Expected::AtMost(0.51),
        ),
        finding(
            "Gaussian or shifted, most directions with four or more units",
            other_max as f64,
            Expected::AtMost(1.),
        ),
        finding(
            "Gaussian or shifted, smallest share of the leading unit in per cent",
            other_share * 100.,
            Expected::AtLeast(99.),
        ),
        finding(
            "Gaussian, runs predicting both leading unit and nearest direction",
            hits as f64,
            Expected::AtLeast(3.),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integral_for_three_equal_magnitudes_includes_the_sign_change() {
        // The integrand is (u²+3)^(-3/2), with primitive u/(3 sqrt(u²+3)).
        for sign in [-1., 1.] {
            let u = [sign, 2., 2., 2.];
            let exact = 3f64.sqrt() * (1. - sign / 2.) / 6.;
            assert!((growth_time(u) - exact).abs() < 1e-13);
            assert!((growth_time(u.map(|x| 3. * x)) * 9. - exact).abs() < 1e-13);
        }
        assert_eq!(predicted_direction([1., -0.5, 2., 3.]), 0);
        assert_eq!(predicted_direction([-1., -0.5, -2., -3.]), 4);
    }

    #[test]
    fn matching_and_shifting_preserve_directions_and_total_size() {
        let start = gaussian(7, WIDTH);
        let times: Vec<_> = start.iter().copied().map(growth_time).collect();
        let (matched, common) = match_times(&start, &times);
        let shifted = shift_norms(&matched);
        let total = |units: &[Unit]| units.iter().map(squared_norm).sum::<f64>();
        assert!((total(&matched) / total(&start) - 1.).abs() < 1e-13);
        for j in 0..WIDTH {
            assert!((growth_time(matched[j]) / common - 1.).abs() < 1e-12);
            assert!((squared_norm(&shifted[(j + 1) % WIDTH]) / squared_norm(&matched[j]) - 1.).abs() < 1e-13);
            for u in [matched[j], shifted[j]] {
                let scale = (squared_norm(&u) / squared_norm(&start[j])).sqrt();
                for (x, y) in u.iter().zip(start[j]) {
                    assert!((x - scale * y).abs() < 1e-13);
                }
            }
        }
    }

    #[test]
    fn full_field_is_the_negative_loss_gradient() {
        let inputs = adam::tetrahedron();
        let loss = |units: &[Unit]| {
            inputs
                .iter()
                .map(|x| {
                    let f: f64 = units
                        .iter()
                        .map(|u| {
                            let z = x.iter().zip(&u[1..]).map(|(x, w)| x * w).sum();
                            u[0] * adam::activation(z)
                        })
                        .sum();
                    (f - 1.).powi(2) / 8.
                })
                .sum::<f64>()
        };
        let mut units = [[0.4, -0.7, 0.2, 0.6], [-0.4, 0.3, 0.8, 0.2]];
        let r = outputs(&units).map(|f| f - 1.);
        for j in 0..units.len() {
            for (k, v) in velocity(units[j], r).into_iter().enumerate() {
                let x = units[j][k];
                units[j][k] = x + 1e-5;
                let plus = loss(&units);
                units[j][k] = x - 1e-5;
                let minus = loss(&units);
                units[j][k] = x;
                assert!((v + (plus - minus) / 2e-5).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn halving_the_step_preserves_the_crossing_and_leader() {
        let start = gaussian(7, 12);
        let (a, t) = flow(&start, SCALE, SCALE * SCALE, STEP);
        let (b, s) = flow(&start, SCALE, SCALE * SCALE, STEP / 2.);
        assert!((t - s).abs() < 1e-10);
        assert_eq!(measure(&start, &a).leader, measure(&start, &b).leader);
        for p in [a, b] {
            assert!((output(&p) / (SCALE * SCALE) - 1.).abs() < 1e-9);
        }
    }
}
