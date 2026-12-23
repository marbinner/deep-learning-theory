//! How much of the training set the loss curve of a network depends on: the rank of the derivatives of
//! the loss in the weights and in the data together, in exact arithmetic, and how much of it is left
//! when the curve is known up to an error.

use dlt_figures::rng::Rng;

use crate::linear_state_rank::{inverse, minus, plus, random, rank};
use crate::nonlinear_state_rank::Activation::{self, Cube, Exponential, Logistic, Square, Tangent};
use crate::nonlinear_state_rank::{Number, Unit, coefficient, difference, product, scaled, sum};
use crate::search_by_width::each;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 9311;

pub static EXPERIMENT: Experiment = Experiment {
    id: "what-a-loss-curve-tells-about-the-data",
    title: "The numbers of the weights and of the training set that a loss curve depends on",
    method: "A network without biases with *d* inputs, one to three hidden layers and *c* outputs is trained by gradient \
             flow on the squared loss of *n* examples. Inputs, labels and starting weights are drawn at random from the \
             integers modulo the prime 2⁶¹ − 1, and all sums and products are exact in this field. The time derivatives \
             of the loss at the start are computed from the power series of the weights, together with their derivatives \
             in every weight, every input and every label. The rank of the matrix of these derivatives is the number of \
             independent numbers of the start and of the training set that the loss curve depends on near this point. \
             There are four more rows than there are weights and data. For the hyperbolic tangent, the logistic \
             function and the exponential function the time derivatives are polynomials in the weights, the data and \
             the values of the hidden units, and these values are drawn at random too. This is no restriction: \
             by Ax's theorem, which is Schanuel's conjecture for functions, the weights, the data and the exponentials \
             of the inputs of the units satisfy no polynomial equation, so a rank that is full for free values is full \
             for typical real weights. A rank modulo a prime can only be too small. \
             The shapes are all those with one to three inputs, one or two outputs, 1, 2, 3, 4 or 6 examples and one of \
             eleven choices of hidden layers with up to three units, for which the number to be found is at most 40. \
             The last findings are in ordinary arithmetic: for one network with the hyperbolic tangent, 2 inputs, 4 \
             hidden units and 5 examples, all drawn from the normal distribution, the derivatives of the loss at 400 \
             times up to 40 are computed along the flow, and the singular values of their matrix, divided by the root of \
             the number of times, are counted.",
    file: file!(),
    run,
};

/// The widths of all layers, from the input to the output, and the number of examples.
#[derive(Clone)]
pub(crate) struct Shape {
    pub(crate) widths: Vec<usize>,
    pub(crate) examples: usize,
}

impl Shape {
    pub(crate) fn new(inputs: usize, hidden: &[usize], outputs: usize, examples: usize) -> Self {
        let widths = [&[inputs], hidden, &[outputs]].concat();
        Shape { widths, examples }
    }

    pub(crate) fn weights(&self) -> usize {
        self.widths.windows(2).map(|pair| pair[0] * pair[1]).sum()
    }

    /// The weights that the training set sees.
    pub(crate) fn seen(&self) -> usize {
        self.weights() - self.widths[1] * self.widths[0].saturating_sub(self.examples)
    }

    /// The labels up to rotations of the outputs, and the inner products of the inputs.
    fn data(&self) -> usize {
        let (inputs, outputs, n) = (self.widths[0], self.widths[self.widths.len() - 1], self.examples);
        let q = inputs.min(n);
        q * n - q * (q - 1) / 2 + n * outputs - outputs * (outputs - 1) / 2
    }
}

/// The training set and the start.
pub(crate) struct Problem {
    shape: Shape,
    activation: Activation,
    /// The weights layer by layer and row by row, then the inputs and then the labels by example.
    numbers: Vec<Number>,
    /// The values of the hidden units at the start, by layer, example and unit.
    free: Vec<Vec<Vec<u64>>>,
}

impl Problem {
    pub(crate) fn random(shape: Shape, activation: Activation) -> Self {
        let mut rng = Rng::new(SEED + shape.widths.iter().fold(shape.examples as u64, |sum, &m| 10 * sum + m as u64));
        let outer = shape.widths[0] + shape.widths[shape.widths.len() - 1];
        let count = shape.weights() + shape.examples * outer;
        let hidden = &shape.widths[1..shape.widths.len() - 1];
        let free = hidden
            .iter()
            .map(|&m| (0..shape.examples).map(|_| (0..m).map(|_| random(&mut rng)).collect()).collect())
            .collect();
        let numbers = (0..count).map(|_| (random(&mut rng), 0)).collect();
        Problem {
            shape,
            activation,
            numbers,
            free,
        }
    }

    /// The derivatives of the first `count` time derivatives of the loss under gradient flow, up to
    /// factors, along the direction that is stored in the numbers.
    fn flow(&self, count: usize) -> Vec<u64> {
        let widths = &self.shape.widths;
        let (inputs, outputs, n) = (widths[0], widths[widths.len() - 1], self.shape.examples);
        let last = widths.len() - 2;
        let starts: Vec<usize> = (0..=last)
            .map(|l| widths.windows(2).take(l).map(|pair| pair[0] * pair[1]).sum())
            .collect();
        let (weights, data) = self.numbers.split_at(self.shape.weights());
        let (x, y) = data.split_at(n * inputs);
        let mut weights: Vec<Vec<Number>> = weights.iter().map(|&w| vec![w]).collect();
        let mut units: Vec<Vec<Vec<Unit>>> = widths[1..=last].iter().map(|&m| vec![vec![Unit::default(); m]; n]).collect();
        // The derivative of the loss in the input of each unit, and that in its value.
        let mut turned: Vec<Vec<Vec<Vec<Number>>>> = widths[1..].iter().map(|&m| vec![vec![Vec::new(); m]; n]).collect();
        let mut pulls = turned.clone();
        let mut found = Vec::new();
        for k in 0..count {
            let mut loss = 0;
            for i in 0..n {
                for l in 0..=last {
                    for j in 0..widths[l + 1] {
                        let row = starts[l] + j * widths[l];
                        let input = sum((0..widths[l]).map(|a| match l {
                            0 => product(x[i * inputs + a], weights[row + a][k]),
                            _ => coefficient(&weights[row + a], &units[l - 1][i][a].value, k),
                        }));
                        if l < last {
                            units[l][i][j].extend(self.activation, input, self.free[l][i][j]);
                        } else {
                            let label = if k == 0 { y[i * outputs + j] } else { (0, 0) };
                            turned[last][i][j].push(difference(input, label));
                            loss = plus(loss, coefficient(&turned[last][i][j], &turned[last][i][j], k).1);
                        }
                    }
                }
                for l in (0..last).rev() {
                    for j in 0..widths[l + 1] {
                        let pull = sum((0..widths[l + 2])
                            .map(|above| coefficient(&weights[starts[l + 1] + above * widths[l + 1] + j], &turned[l + 1][i][above], k)));
                        pulls[l][i][j].push(pull);
                        let next = coefficient(&pulls[l][i][j], &units[l][i][j].slope, k);
                        turned[l][i][j].push(next);
                    }
                }
            }
            found.push(loss);
            let step = minus(0, inverse(k as u64 + 1));
            for l in 0..=last {
                for j in 0..widths[l + 1] {
                    for a in 0..widths[l] {
                        let slope = sum((0..n).map(|i| match l {
                            0 => product(x[i * inputs + a], turned[0][i][j][k]),
                            _ => coefficient(&turned[l][i][j], &units[l - 1][i][a].value, k),
                        }));
                        weights[starts[l] + j * widths[l] + a].push(scaled(step, slope));
                    }
                }
            }
        }
        found
    }

    /// The rank of the derivatives in the first `directions` numbers.
    pub(crate) fn rank(mut self, directions: usize) -> usize {
        let columns = (0..directions)
            .map(|direction| {
                self.numbers[direction].1 = 1;
                let column = self.flow(directions + 4);
                self.numbers[direction].1 = 0;
                column
            })
            .collect();
        rank(columns)
    }
}

/// The derivatives of the loss of a two-layer network with the hyperbolic tangent along gradient flow, by
/// the numbers of the start and the training set and then by time.
fn sensitivity(inputs: usize, width: usize, n: usize, times: usize, end: f64) -> Vec<Vec<f64>> {
    const STEPS: usize = 20;
    let mut rng = Rng::new(SEED);
    let start: Vec<f64> = (0..width * (inputs + 1)).map(|_| rng.normal()).collect();
    let data: Vec<f64> = (0..n * (inputs + 1)).map(|_| rng.normal()).collect();
    // The loss and minus its gradient, and the derivatives of both along (`moved`, `shifted`).
    let slope = |state: &[f64], moved: &[f64], shifted: &[f64]| {
        let (mut down, mut tilt) = (vec![0.0; state.len()], vec![0.0; state.len()]);
        let mut change = 0.0;
        for i in 0..n {
            let (x, dx) = (&data[i * (inputs + 1)..][..=inputs], &shifted[i * (inputs + 1)..][..=inputs]);
            let units: Vec<(f64, f64)> = (0..width)
                .map(|j| {
                    let (w, dw) = (&state[j * (inputs + 1)..], &moved[j * (inputs + 1)..]);
                    let z: f64 = (0..inputs).map(|a| w[a] * x[a]).sum();
                    let dz: f64 = (0..inputs).map(|a| dw[a] * x[a] + w[a] * dx[a]).sum();
                    (z.tanh(), dz)
                })
                .collect();
            let (mut error, mut derror) = (-x[inputs], -dx[inputs]);
            for (j, &(h, dz)) in units.iter().enumerate() {
                let (a, da) = (state[j * (inputs + 1) + inputs], moved[j * (inputs + 1) + inputs]);
                error += a * h;
                derror += da * h + a * (1.0 - h * h) * dz;
            }
            change += error * derror;
            for (j, &(h, dz)) in units.iter().enumerate() {
                let at = j * (inputs + 1);
                let (a, da) = (state[at + inputs], moved[at + inputs]);
                let (s, dh) = (1.0 - h * h, (1.0 - h * h) * dz);
                let (pull, dpull) = (error * a * s, derror * a * s + error * da * s - 2.0 * error * a * h * dh);
                for l in 0..inputs {
                    down[at + l] -= pull * x[l];
                    tilt[at + l] -= dpull * x[l] + pull * dx[l];
                }
                down[at + inputs] -= error * h;
                tilt[at + inputs] -= derror * h + error * dh;
            }
        }
        (down, tilt, change)
    };
    let ahead = |x: &[f64], v: &[f64], h: f64| -> Vec<f64> { x.iter().zip(v).map(|(x, v)| x + h * v).collect() };
    let step = end / (times * STEPS) as f64;
    each((start.len() + data.len()) as u64, |direction| {
        let direction = direction as usize;
        let (mut state, mut moved, mut shifted) = (start.clone(), vec![0.0; start.len()], vec![0.0; data.len()]);
        match direction.checked_sub(start.len()) {
            Some(at) => shifted[at] = 1.0,
            None => moved[direction] = 1.0,
        }
        let mut curve = Vec::new();
        for count in 0..times * STEPS {
            let (k1, l1, change) = slope(&state, &moved, &shifted);
            if count % STEPS == 0 {
                curve.push(change);
            }
            let (k2, l2, _) = slope(&ahead(&state, &k1, step / 2.0), &ahead(&moved, &l1, step / 2.0), &shifted);
            let (k3, l3, _) = slope(&ahead(&state, &k2, step / 2.0), &ahead(&moved, &l2, step / 2.0), &shifted);
            let (k4, l4, _) = slope(&ahead(&state, &k3, step), &ahead(&moved, &l3, step), &shifted);
            for (x, [a, b, c, d]) in [(&mut state, [&k1, &k2, &k3, &k4]), (&mut moved, [&l1, &l2, &l3, &l4])] {
                for (at, x) in x.iter_mut().enumerate() {
                    *x += step / 6.0 * (a[at] + 2.0 * b[at] + 2.0 * c[at] + d[at]);
                }
            }
        }
        curve
    })
}

/// The singular values of a matrix that is given by its columns, by rotations of pairs of columns.
fn singular_values(mut columns: Vec<Vec<f64>>) -> Vec<f64> {
    let dot = |x: &[f64], y: &[f64]| x.iter().zip(y).map(|(x, y)| x * y).sum::<f64>();
    for _ in 0..60 {
        let mut largest = 0.0_f64;
        for i in 0..columns.len() {
            for j in i + 1..columns.len() {
                let (head, tail) = columns.split_at_mut(j);
                let (x, y) = (&mut head[i], &mut tail[0]);
                let (a, b, c) = (dot(x, x), dot(y, y), dot(x, y));
                if c.abs() <= 1e-15 * (a * b).sqrt() {
                    continue;
                }
                largest = largest.max(c.abs() / (a * b).sqrt());
                let turn = (b - a) / (2.0 * c);
                let tangent = turn.signum() / (turn.abs() + turn.hypot(1.0));
                let cosine = 1.0 / tangent.hypot(1.0);
                for (x, y) in x.iter_mut().zip(y.iter_mut()) {
                    (*x, *y) = (cosine * (*x - tangent * *y), cosine * (tangent * *x + *y));
                }
            }
        }
        if largest < 1e-13 {
            break;
        }
    }
    let mut values: Vec<f64> = columns.iter().map(|x| dot(x, x).sqrt()).collect();
    values.sort_by(|x, y| y.total_cmp(x));
    values
}

const HIDDEN: [&[usize]; 11] = [
    &[1],
    &[2],
    &[3],
    &[1, 1],
    &[2, 1],
    &[1, 2],
    &[2, 2],
    &[3, 2],
    &[1, 1, 1],
    &[2, 2, 2],
    &[2, 1, 2],
];

fn shapes(outputs: usize) -> impl Iterator<Item = Shape> {
    let sizes = (1..=3).flat_map(|inputs| [1, 2, 3, 4, 6].map(|n| (inputs, n)));
    sizes
        .flat_map(move |(inputs, n)| HIDDEN.map(|hidden| Shape::new(inputs, hidden, outputs, n)))
        .filter(|shape| shape.seen() + shape.data() <= 40)
}

fn run() -> Vec<Finding> {
    let mut found = Vec::new();
    let mut exactly = |name: String, value: usize, expected: usize| {
        found.push(Finding {
            name,
            value: value as f64,
            expected: Expected::Near {
                value: expected as f64,
                within: 0.0,
            },
        });
    };
    for outputs in 1..=2 {
        let cases: Vec<(Shape, Activation)> = shapes(outputs)
            .flat_map(|shape| [Tangent, Logistic, Exponential].map(|activation| (shape.clone(), activation)))
            .collect();
        let right = each(cases.len() as u64, |at| {
            let (shape, activation) = cases[at as usize].clone();
            let (all, expected) = (
                shape.weights() + shape.examples * (shape.widths[0] + outputs),
                shape.seen() + shape.data(),
            );
            Problem::random(shape, activation).rank(all) == expected
        });
        exactly(
            format!(
                "tanh, logistic and exponential, *c* = {outputs}: cases in which the loss curve depends on all weights that \
                 the data see and on the whole training set, up to rotations, of {}",
                right.len()
            ),
            right.iter().filter(|&&right| right).count(),
            right.len(),
        );
        if outputs == 1 {
            let fewer = cases.iter().filter(|(shape, _)| shape.examples < shape.seen()).count();
            exactly("those of them with fewer examples than weights".into(), fewer, 417);
        }
    }
    let deep: Vec<(Shape, Activation)> = (1..=3)
        .flat_map(|inputs| (1..=3).flat_map(move |n| HIDDEN[3..].iter().map(move |hidden| Shape::new(inputs, hidden, 1, n))))
        .flat_map(|shape| [Square, Cube, Tangent, Logistic, Exponential].map(|activation| (shape.clone(), activation)))
        .collect();
    let right = each(deep.len() as u64, |at| {
        let (shape, activation) = deep[at as usize].clone();
        let (weights, seen) = (shape.weights(), shape.seen());
        Problem::random(shape, activation).rank(weights) == seen
    });
    exactly(
        format!(
            "square, cube, tanh, logistic and exponential, two and three hidden layers, a fixed training set: cases in which \
             the loss curve depends on all weights that the data see, of {}",
            right.len()
        ),
        right.iter().filter(|&&right| right).count(),
        right.len(),
    );
    for (activation, n, expected) in [
        (Square, 1, 6),
        (Square, 2, 7),
        (Square, 6, 7),
        (Tangent, 1, 6),
        (Tangent, 2, 8),
        (Tangent, 6, 16),
    ] {
        let shape = Shape::new(1, &[2], 1, n);
        let all = shape.weights() + 2 * n;
        exactly(
            format!(
                "{}, *d* = 1, 2 hidden units, *n* = {n}: independent numbers in the loss curve",
                activation.name()
            ),
            Problem::random(shape, activation).rank(all),
            expected,
        );
    }
    const TIMES: usize = 400;
    let values = singular_values(sensitivity(2, 4, 5, TIMES, 40.0));
    for (digits, expected) in [(2, 8), (4, 14), (6, 18)] {
        let count = values
            .iter()
            .filter(|&&value| value / (TIMES as f64).sqrt() > 10f64.powi(-digits))
            .count();
        exactly(
            format!("tanh, *d* = 2, 4 hidden units, *n* = 5, of 26 numbers: those that move the curve by more than 10⁻{digits}"),
            count,
            expected,
        );
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_unit_and_one_example_with_the_exponential_function_have_four_numbers() {
        // The start of the output weight and of the input of the unit, the length of the input, and the label.
        let shape = Shape::new(2, &[1], 1, 1);
        assert_eq!(shape.seen() + shape.data(), 4);
        assert_eq!(Problem::random(shape, Exponential).rank(6), 4);
    }

    #[test]
    fn the_singular_values_of_a_small_matrix_are_right() {
        // The columns (3, 4) and (0, 5): the squares of the singular values are 45 and 5.
        let values = singular_values(vec![vec![3.0, 4.0], vec![0.0, 5.0]]);
        assert!((values[0] - 45f64.sqrt()).abs() < 1e-12 && (values[1] - 5f64.sqrt()).abs() < 1e-12);
    }
}
