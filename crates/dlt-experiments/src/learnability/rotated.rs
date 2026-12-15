//! Unknown orthogonal images of the eight-dimensional cube. Only the
//! evaluator gets the true coordinates and the full list of vertices.
use super::{Rng, draw, products, scan, score};

pub const D: usize = 8;
pub const SIGNAL: f64 = 0.5;
pub type Point = [f64; D];
pub type Pair = (Point, f64);

pub fn dot(a: &Point, b: &Point) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn residual(mut v: Point, basis: &[Point]) -> Point {
    for axis in basis {
        let t = dot(&v, axis);
        for j in 0..D {
            v[j] -= t * axis[j];
        }
    }
    v
}

fn unit(v: Point) -> Point {
    let norm = dot(&v, &v).sqrt();
    assert!(norm > 1e-9);
    v.map(|x| x / norm)
}

pub fn hidden_weights(seed: u64, width: usize) -> impl Iterator<Item = Point> {
    let mut rng = Rng::new(seed);
    (0..width).map(move |_| std::array::from_fn(|_| rng.normal()))
}

pub(crate) fn rotation(seed: u64) -> Vec<Point> {
    let mut rng = Rng::new(40_000 + seed);
    let mut axes = Vec::new();
    for _ in 0..D {
        let v = std::array::from_fn(|_| rng.normal());
        let u = residual(v, &axes);
        axes.push(unit(residual(u, &axes)));
    }
    axes
}

pub(crate) fn rotate(x: &Point, axes: &[Point]) -> Point {
    std::array::from_fn(|j| axes.iter().zip(x).map(|(a, t)| a[j] * t).sum())
}

// Each squared distance of four exposes one line. Its orientation, like
// the order of the recovered coordinates, does not affect the product family.
fn recover(inputs: &[Point]) -> Vec<Point> {
    let mut lines = Vec::new();
    for (i, x) in inputs.iter().enumerate() {
        for y in &inputs[..i] {
            let delta = std::array::from_fn(|j| x[j] - y[j]);
            if (dot(&delta, &delta) - 4.).abs() > 1e-8 {
                continue;
            }
            let v = residual(delta, &lines);
            if dot(&v, &v) < 1e-8 {
                continue;
            }
            lines.push(unit(v));
            if lines.len() == D - 1 {
                let final_axis = (0..D)
                    .map(|j| {
                        let mut e = [0.; D];
                        e[j] = 1.;
                        residual(e, &lines)
                    })
                    .max_by(|a, b| dot(a, a).total_cmp(&dot(b, b)))
                    .unwrap();
                lines.push(unit(final_axis));
                return lines;
            }
        }
    }
    lines
}

fn signs(x: &Point, basis: &[Point]) -> u32 {
    basis
        .iter()
        .enumerate()
        .fold(0, |mask, (i, v)| mask | (((dot(x, v) < 0.) as u32) << i))
}

fn product(mask: u32, bits: u32) -> f64 {
    if (mask & bits).count_ones().is_multiple_of(2) { 1. } else { -1. }
}

#[derive(Clone, Copy)]
struct Fit {
    mask: u32,
    weight: f64,
}

fn fit(train: &[Pair], basis: &[Point], all_degrees: bool) -> Fit {
    if basis.len() != D {
        return Fit { mask: 0, weight: 0. };
    }
    let encoded: Vec<_> = train.iter().map(|(x, y)| (signs(x, basis), *y)).collect();
    let mut best = Fit { mask: 0, weight: 0. };
    for mask in 1u32..(1 << D) {
        if !all_degrees && !matches!(mask.count_ones(), 1 | 3) {
            continue;
        }
        let weight = encoded.iter().map(|&(x, y)| product(mask, x) * y).sum::<f64>() / encoded.len() as f64;
        if weight.abs() > best.weight.abs() {
            best = Fit { mask, weight };
        }
    }
    best
}

// Construct the hidden linear forms in observed coordinates. The same
// forms, with different readouts, implement the chosen product in both nets.
fn construction_error(f: Fit, basis: &[Point], test: &[Pair]) -> f64 {
    if f.mask == 0 {
        return 0.;
    }
    let degree = f.mask.count_ones();
    let divisor = match degree {
        1 => 2.,
        3 => 48.,
        _ => unreachable!(),
    };
    let mut units = Vec::new();
    for flip in 0..1u32 << D {
        if flip & !f.mask != 0 {
            continue;
        }
        let direction = std::array::from_fn(|j| {
            basis
                .iter()
                .enumerate()
                .filter(|(i, _)| f.mask & (1 << i) != 0)
                .map(|(i, v)| v[j] * product(1 << i, flip))
                .sum()
        });
        units.push((direction, f.weight * product(f.mask, flip)));
    }
    let mut error = 0_f64;
    for (x, _) in test {
        let want = f.weight * product(f.mask, signs(x, basis));
        let (mut cubic, mut relu) = (0., 0.);
        for (v, a) in &units {
            let z = dot(v, x);
            cubic += a * z.powi(3) / divisor;
            relu += a * (z - (degree - 1) as f64).max(0.);
        }
        error = error.max((want - cubic).abs()).max((want - relu).abs());
    }
    error
}

pub struct Trial {
    pub train: Vec<Pair>,
    // The second component is the regression function at a vertex.
    pub test: Vec<Pair>,
    pub basis_found: bool,
    pub known_gain: f64,
    pub third_gain: f64,
    pub all_gain: f64,
    pub degree: u32,
    pub construction_error: f64,
}

pub fn trial(seed: u64, n: usize) -> Trial {
    let features = products(D);
    let (data, truth) = draw(D, &features, n, SIGNAL, seed);
    let axes = rotation(seed);
    let mut train = Vec::new();
    for i in 0..n {
        let value = |j: usize| {
            if data[(i / 32) * (D + 1) + j] & (1 << (i % 32)) == 0 {
                1.
            } else {
                -1.
            }
        };
        let x = std::array::from_fn(value);
        train.push((rotate(&x, &axes), value(D)));
    }
    let basis = recover(&train.iter().map(|t| t.0).collect::<Vec<_>>());
    let restricted = fit(&train, &basis, false);
    let unrestricted = fit(&train, &basis, true);
    let test: Vec<_> = (0..(1 << D))
        .map(|mask| {
            let x = std::array::from_fn(|j| product(1 << j, mask));
            let y = features[truth.index].iter().fold(SIGNAL * truth.sign, |y, &j| y * x[j as usize]);
            (rotate(&x, &axes), y)
        })
        .collect();
    let gain = |f: Fit| {
        1. - test
            .iter()
            .map(|(x, y)| {
                let prediction = f.weight * product(f.mask, signs(x, &basis));
                (prediction - y).powi(2)
            })
            .sum::<f64>()
            / (test.len() as f64 * SIGNAL.powi(2))
    };
    Trial {
        basis_found: basis.len() == D,
        known_gain: score(scan(&data, D, n, &features), &data, D, n, &features, truth).gain,
        third_gain: gain(restricted),
        all_gain: gain(unrestricted),
        degree: if truth.index < D { 1 } else { 3 },
        construction_error: construction_error(restricted, &basis, &test),
        train,
        test,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seven_edges_give_the_remaining_line_and_six_do_not() {
        let axes = rotation(8940);
        let mut points = vec![rotate(&[1.; D], &axes)];
        for j in 0..D - 1 {
            let mut x = [1.; D];
            x[j] = -1.;
            points.push(rotate(&x, &axes));
        }
        assert_eq!(recover(&points[..D - 1]).len(), D - 2);
        let basis = recover(&points);
        assert_eq!(basis.len(), D);
        for v in &axes {
            assert!(basis.iter().any(|w| dot(v, w).abs() > 1. - 1e-10));
        }
    }
    #[test]
    fn a_complete_rotated_cube_recovers_a_product_of_unknown_order() {
        let axes = rotation(8932);
        let train: Vec<_> = (0..256)
            .map(|mask| {
                let x = std::array::from_fn(|i| product(1 << i, mask));
                (rotate(&x, &axes), -product(0b1011_1101, mask))
            })
            .collect();
        let basis = recover(&train.iter().map(|p| p.0).collect::<Vec<_>>());
        let f = fit(&train, &basis, true);
        for (x, y) in &train {
            assert_eq!(f.weight * product(f.mask, signs(x, &basis)), *y);
        }
        assert_eq!(fit(&train, &basis, false).weight, 0.);
    }
}
