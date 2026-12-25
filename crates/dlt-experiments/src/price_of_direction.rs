//! The time networks need to find a hidden direction, over the time before which none can.

use std::f64::consts::{FRAC_1_SQRT_2, PI};

use dlt_figures::rng::Rng;

use crate::integrate::until;
use crate::search_by_width::each;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 1414;

pub static EXPERIMENT: Experiment = Experiment {
    id: "price-of-a-hidden-direction",
    title: "Time that small networks need to find a hidden direction, over the lower bound of the theorem",
    method: "The label is the normalized Hermite polynomial of degree *κ* of the hidden coordinate of a Gaussian input. A network reads \
             the input through *m* weight vectors without biases, which start orthonormal with the overlap *ρ*₀. The \
             layers behind have biases and random weights at the start, except that the last layer starts at zero. Only the directions \
             of the weight vectors and the hidden direction matter, so the expected squared loss is a Gaussian mean over \
             *m* + 1 coordinates, computed with 32 Gauss–Hermite nodes in each of two coordinates, or 12 in each of three, which gives the time to about 4 %. Gradient flow of all layers, \
             or motion with the gradient as force from rest and without friction, is solved by the method of Dormand and Prince with a relative \
             error of 10⁻⁴, until the overlap has grown by the factor *κ*/(*κ* − 1) or the loss has \
             fallen as far as the theorem allows for that. The time is divided by *T*\\*, for the motion \
             without friction by the root of half of *T*\\*.",
    file: file!(),
    run,
};

#[derive(Clone, Copy)]
enum Activation {
    Square,
    /// The error function of *h*/√2, which has no singularity that would spoil the quadrature.
    Erf,
    Softplus,
}

impl Activation {
    fn at(self, h: f64) -> (f64, f64) {
        match self {
            Activation::Square => (0.5 * h * h, h),
            Activation::Erf => (error_function(h * FRAC_1_SQRT_2), (0.5 * PI).sqrt().recip() * (-0.5 * h * h).exp()),
            Activation::Softplus => {
                let up = h.exp();
                ((0.5 * (1.0 + up)).ln(), up / (1.0 + up))
            }
        }
    }
}

/// The error function, by the approximation of Abramowitz and Stegun 7.1.26 with an error below 1.5·10⁻⁷.
fn error_function(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let series = t * (0.254_829_592 + t * (-0.284_496_736 + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    (1.0 - series * (-x * x).exp()).copysign(x)
}

struct Case {
    name: &'static str,
    degree: i32,
    /// The number of weight vectors of the first layer, then the units of the layers behind.
    widths: &'static [usize],
    activation: Activation,
    overlap: f64,
    /// Motion with the gradient as force in the place of gradient flow.
    momentum: bool,
}

const fn case(name: &'static str, degree: i32, widths: &'static [usize], activation: Activation, overlap: f64) -> Case {
    Case {
        name,
        degree,
        widths,
        activation,
        overlap,
        momentum: false,
    }
}

const CASES: [Case; 7] = [
    case("quadratic neuron", 2, &[1], Activation::Square, 0.1),
    Case {
        momentum: true,
        ..case("quadratic neuron without friction", 2, &[1], Activation::Square, 0.1)
    },
    case("erf network, widths 2 and 6", 2, &[2, 6], Activation::Erf, 0.2),
    case("erf network, widths 2, 6 and 6", 2, &[2, 6, 6], Activation::Erf, 0.2),
    case("softplus network, widths 2 and 6", 2, &[2, 6], Activation::Softplus, 0.2),
    case("erf network, widths 1 and 6", 3, &[1, 6], Activation::Erf, 0.2),
    case("softplus network, widths 2 and 6", 3, &[2, 6], Activation::Softplus, 0.2),
];

/// The normalized Hermite polynomial of a degree.
fn hermite(degree: i32, x: f64) -> f64 {
    let (mut before, mut now) = (0.0, 1.0);
    for j in 0..degree {
        let j = f64::from(j);
        (before, now) = (now, (x * now - j.sqrt() * before) / (j + 1.0).sqrt());
    }
    now
}

/// The nodes and weights of Gauss-Hermite quadrature for a standard Gaussian variable.
fn gauss_hermite(count: usize) -> Vec<(f64, f64)> {
    let n = count as i32;
    // The roots of a Hermite polynomial interlace those of the next, so each is found by
    // halving an interval between two roots of the one before.
    let mut roots: Vec<f64> = Vec::new();
    for degree in 1..=n {
        let edge = 2.0 * f64::from(degree).sqrt() + 1.0;
        let ends: Vec<f64> = std::iter::once(-edge).chain(roots.iter().copied()).chain([edge]).collect();
        roots = ends
            .windows(2)
            .map(|pair| {
                let (mut low, mut high) = (pair[0], pair[1]);
                let sign = hermite(degree, low).signum();
                for _ in 0..80 {
                    let middle = 0.5 * (low + high);
                    if hermite(degree, middle).signum() == sign {
                        low = middle
                    } else {
                        high = middle
                    }
                }
                0.5 * (low + high)
            })
            .collect();
    }
    roots
        .into_iter()
        .map(|x| (x, 1.0 / (f64::from(n) * hermite(n - 1, x).powi(2))))
        .collect()
}

/// A network behind a first layer without biases, and the points at which its loss is measured.
struct Model {
    /// The number of inputs and outputs of each layer.
    shapes: Vec<(usize, usize)>,
    activation: Activation,
    points: Vec<(Vec<f64>, f64, f64)>,
}

impl Model {
    fn new(case: &Case) -> Model {
        let inputs = case.widths[0] + 1;
        let nodes = if inputs == 2 { 32 } else { 12 };
        let rule = gauss_hermite(nodes);
        let points = (0..nodes.pow(inputs as u32))
            .map(|index| {
                let place: Vec<(f64, f64)> = (0..inputs).map(|i| rule[index / nodes.pow(i as u32) % nodes]).collect();
                let x: Vec<f64> = place.iter().map(|(x, _)| *x).collect();
                let y = hermite(case.degree, x[0]);
                (x, y, place.iter().map(|(_, weight)| weight).product())
            })
            .collect();
        let mut sizes = vec![inputs];
        sizes.extend(case.widths);
        sizes.push(1);
        Model {
            shapes: sizes.windows(2).map(|pair| (pair[0], pair[1])).collect(),
            activation: case.activation,
            points,
        }
    }

    /// The number of weights of a layer for each of its outputs. All but the first have biases.
    fn columns(&self, layer: usize) -> usize {
        self.shapes[layer].0 + usize::from(layer > 0)
    }

    /// Weights with orthonormal rows of the first layer, random ones behind and zeros at the end.
    fn start(&self, overlap: f64, rng: &mut Rng) -> Vec<f64> {
        let (inputs, rows) = self.shapes[0];
        let mut u = vec![0.0; rows];
        rng.sphere(&mut u, 1.0);
        let mut weights = Vec::new();
        for i in 0..rows {
            weights.push(overlap * u[i]);
            for j in 0..inputs - 1 {
                weights.push(f64::from(i == j) - u[i] * u[j] * (1.0 - (1.0 - overlap * overlap).sqrt()));
            }
        }
        for layer in 1..self.shapes.len() {
            let (inputs, outputs) = self.shapes[layer];
            let last = layer + 1 == self.shapes.len();
            for _ in 0..outputs {
                weights.extend((0..inputs).map(|_| if last { 0.0 } else { rng.normal() / (inputs as f64).sqrt() }));
                weights.push(if last { 0.0 } else { 0.3 * rng.normal() });
            }
        }
        weights
    }

    /// The loss, and the descent direction if there is a place for it.
    fn descend(&self, weights: &[f64], mut out: Option<&mut [f64]>) -> f64 {
        if let Some(out) = &mut out {
            out.fill(0.0);
        }
        let depth = self.shapes.len();
        let mut offsets = vec![0];
        for layer in 0..depth {
            offsets.push(offsets[layer] + self.columns(layer) * self.shapes[layer].1);
        }
        let mut values: Vec<Vec<f64>> = (0..depth).map(|layer| vec![1.0; self.columns(layer)]).collect();
        let mut slopes: Vec<Vec<f64>> = values.clone();
        let widest = self.shapes.iter().map(|shape| shape.0.max(shape.1)).max().unwrap();
        let (mut back, mut below) = (vec![0.0; widest], vec![0.0; widest]);
        let mut loss = 0.0;
        for (x, y, weight) in &self.points {
            values[0].copy_from_slice(x);
            let mut output = 0.0;
            for layer in 0..depth {
                let columns = self.columns(layer);
                let matrix = &weights[offsets[layer]..offsets[layer + 1]];
                for (i, row) in matrix.chunks(columns).enumerate() {
                    let h: f64 = row.iter().zip(&values[layer]).map(|(a, b)| a * b).sum();
                    if layer + 1 == depth {
                        output = h;
                    } else {
                        (values[layer + 1][i], slopes[layer + 1][i]) = self.activation.at(h);
                    }
                }
            }
            loss += 0.5 * weight * (output - y).powi(2);
            let Some(out) = &mut out else { continue };
            back[0] = weight * (y - output);
            for layer in (0..depth).rev() {
                let (columns, (inputs, outputs)) = (self.columns(layer), self.shapes[layer]);
                below[..inputs].fill(0.0);
                for (i, &error) in back[..outputs].iter().enumerate() {
                    let at = offsets[layer] + i * columns;
                    for j in 0..columns {
                        out[at + j] += error * values[layer][j];
                    }
                    for j in 0..inputs {
                        below[j] += error * weights[at + j];
                    }
                }
                if layer > 0 {
                    for j in 0..inputs {
                        back[j] = below[j] * slopes[layer][j];
                    }
                }
            }
        }
        loss
    }

    /// The length of the projection of the hidden direction onto the span of the first layer.
    fn overlap(&self, weights: &[f64]) -> f64 {
        let (inputs, rows) = self.shapes[0];
        let mut basis: Vec<Vec<f64>> = Vec::new();
        for i in 0..rows {
            let mut row = weights[i * inputs..(i + 1) * inputs].to_vec();
            for _ in 0..2 {
                for known in &basis {
                    let along: f64 = row.iter().zip(known).map(|(a, b)| a * b).sum();
                    row.iter_mut().zip(known).for_each(|(a, b)| *a -= along * b);
                }
            }
            let length = row.iter().map(|x| x * x).sum::<f64>().sqrt();
            row.iter_mut().for_each(|x| *x /= length);
            basis.push(row);
        }
        basis.iter().map(|row| row[0] * row[0]).sum::<f64>().sqrt()
    }
}

/// The time before which the theorem excludes a find, for unit weight vectors and a label of
/// variance one.
fn bound(degree: i32, overlap: f64) -> f64 {
    let k = f64::from(degree);
    2.0 * (k - 1.0).powi(2 * degree - 2) / k.powi(2 * degree) * overlap.powi(2 - 2 * degree)
}

fn time_over_bound(case: &Case, seed: u64) -> f64 {
    let model = Model::new(case);
    let start = model.start(case.overlap, &mut Rng::new(seed));
    let k = f64::from(case.degree);
    let grown = k / (k - 1.0) * case.overlap;
    let floor = 0.5 - 0.5 * grown.powi(2 * case.degree);
    let size = start.len();
    let found = |state: &[f64]| model.overlap(&state[..size]) >= grown || model.descend(&state[..size], None) <= floor;
    let limit = bound(case.degree, case.overlap);
    let (state, unit) = if case.momentum {
        (start.iter().copied().chain(vec![0.0; size]).collect(), (limit / 2.0).sqrt())
    } else {
        (start, limit)
    };
    let field = |state: &[f64], out: &mut [f64]| {
        if case.momentum {
            let (place, speed) = state.split_at(size);
            out[..size].copy_from_slice(speed);
            model.descend(place, Some(&mut out[size..]));
        } else {
            model.descend(state, Some(out));
        }
    };
    until(field, state, 1000.0 * unit, 1e-4, found).map_or(f64::INFINITY, |(time, _)| time / unit)
}

fn run() -> Vec<Finding> {
    let times = each(CASES.len() as u64, |i| time_over_bound(&CASES[i as usize], SEED + i));
    CASES
        .iter()
        .zip(times)
        .map(|(case, value)| Finding {
            name: format!(
                "{}, *κ* = {}, start at {}: time over the bound",
                case.name, case.degree, case.overlap
            ),
            value,
            expected: Expected::AtLeast(1.0),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quadrature_knows_the_gaussian_means() {
        let rule = gauss_hermite(12);
        let mean = |f: &dyn Fn(f64) -> f64| rule.iter().map(|(x, weight)| weight * f(*x)).sum::<f64>();
        for (power, expected) in [(0, 1.0), (1, 0.0), (2, 1.0), (4, 3.0), (6, 15.0), (8, 105.0)] {
            assert!((mean(&|x| x.powi(power)) - expected).abs() < 1e-9 * (1.0 + expected), "{power}");
        }
        assert!((mean(&|x| hermite(3, x).powi(2)) - 1.0).abs() < 1e-10);
        assert!(mean(&|x| hermite(3, x) * hermite(2, x) * x.powi(2)).abs() < 1e-10);
    }

    #[test]
    fn the_descent_direction_is_that_of_the_loss() {
        for case in &CASES[3..6] {
            let model = Model::new(case);
            let mut rng = Rng::new(7);
            let mut weights = model.start(0.4, &mut rng);
            weights.iter_mut().for_each(|w| *w += 0.1 * rng.normal());
            let mut down = vec![0.0; weights.len()];
            model.descend(&weights, Some(&mut down));
            for i in (0..weights.len()).step_by(5) {
                let at = |h: f64| {
                    let mut moved = weights.clone();
                    moved[i] += h;
                    model.descend(&moved, None)
                };
                let slope = (at(1e-5) - at(-1e-5)) / 2e-5;
                assert!((slope + down[i]).abs() < 1e-7, "{}: {slope} against {}", case.name, -down[i]);
            }
        }
    }

    #[test]
    fn the_start_has_the_overlap_that_was_asked_for() {
        let model = Model::new(&CASES[2]);
        let start = model.start(0.2, &mut Rng::new(3));
        assert!((model.overlap(&start) - 0.2).abs() < 1e-12);
        assert!((model.descend(&start, None) - 0.5).abs() < 1e-10);
    }
}
