//! How many numbers the rest of the loss curve of a two-layer network with a nonlinear activation
//! depends on: the rank of the derivatives of the loss in the weights, in exact arithmetic.

use dlt_figures::rng::Rng;

use crate::linear_state_rank::{inverse, minus, plus, random, rank, times};
use crate::search_by_width::each;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 9281;

pub static EXPERIMENT: Experiment = Experiment {
    id: "numbers-that-a-nonlinear-network-needs",
    title: "The numbers that the loss curve of a two-layer network with a nonlinear activation depends on",
    method: "A two-layer network with *d* inputs, *m* hidden units and *c* outputs is trained on the squared loss of \
             *n* examples. Inputs, labels and starting weights are drawn at random from the integers modulo the prime \
             2⁶¹ − 1, and all sums and products are exact in this field. For gradient flow the time derivatives of the \
             loss at the start are computed from the power series of the weights, together with their derivatives in \
             every weight. For gradient descent the losses after each step take their place. The rank of the matrix of \
             these derivatives is the number of independent numbers of the start that the loss curve depends on near \
             this start. There are three more rows than the network has weights. For the hyperbolic tangent, the \
             logistic function and the exponential function the time derivatives of the loss are polynomials in the \
             weights, the data and the values of the hidden units, because the slope of the activation is a polynomial \
             in its value. The values at the start are drawn at random too. This is no restriction. By the theorem of Lindemann \
             and Weierstrass the exponentials of typical algebraic numbers satisfy no polynomial equation, so a rank \
             that is full for free values is full for typical real weights. A rank modulo a prime can only be too small. \
             The last activation is the function φ with φ′(ρ(t)) = √(1 + t²), where ρ is an integral of √(1 + t²). It is \
             run with as many examples as inputs, where the values at the start are free coordinates of the weights.",
    file: file!(),
    run,
};

/// A number and its derivative along one direction in the space of the weights.
pub(crate) type Number = (u64, u64);

fn add(x: Number, y: Number) -> Number {
    (plus(x.0, y.0), plus(x.1, y.1))
}

pub(crate) fn scaled(factor: u64, x: Number) -> Number {
    (times(factor, x.0), times(factor, x.1))
}

pub(crate) fn product(x: Number, y: Number) -> Number {
    (times(x.0, y.0), plus(times(x.0, y.1), times(x.1, y.0)))
}

pub(crate) fn difference(x: Number, y: Number) -> Number {
    (minus(x.0, y.0), minus(x.1, y.1))
}

fn quotient(x: Number, y: Number) -> Number {
    let (value, over) = (times(x.0, inverse(y.0)), inverse(y.0));
    (value, times(minus(x.1, times(value, y.1)), over))
}

pub(crate) fn sum(terms: impl Iterator<Item = Number>) -> Number {
    terms.fold((0, 0), add)
}

/// The coefficient of order `k` of the product of two power series.
pub(crate) fn coefficient(x: &[Number], y: &[Number], k: usize) -> Number {
    sum((0..=k).map(|i| product(x[i], y[k - i])))
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Activation {
    Linear,
    Square,
    Cube,
    Tangent,
    Logistic,
    Exponential,
    /// The function *φ* with *φ′*(*ρ*(*t*)) = √(1 + *t*²) for an integral *ρ* of √(1 + *t*²).
    Root,
}

use Activation::{Cube, Exponential, Linear, Logistic, Root, Square, Tangent};

impl Activation {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Linear => "linear",
            Square => "square",
            Cube => "cube",
            Tangent => "tanh",
            Logistic => "logistic",
            Exponential => "exponential",
            Root => "slope √(1 + t²)",
        }
    }
}

/// The input, the value and the slope of one hidden unit on one example, as power series in time.
#[derive(Clone, Default)]
pub(crate) struct Unit {
    input: Vec<Number>,
    pub(crate) value: Vec<Number>,
    pub(crate) slope: Vec<Number>,
    /// The inner variable *t* of the activation with the slope √(1 + *t*²).
    inner: Vec<Number>,
}

impl Unit {
    /// Adds the next coefficient of the three series. `free` is the value at the start for the
    /// activations whose value is not a polynomial in the input.
    pub(crate) fn extend(&mut self, activation: Activation, input: Number, free: u64) {
        self.input.push(input);
        let k = self.input.len() - 1;
        let one = u64::from(k == 0);
        let square = |x: &[Number]| coefficient(x, x, k);
        match activation {
            Linear => {
                self.value.push(input);
                self.slope.push((one, 0));
            }
            Square => {
                self.value.push(square(&self.input));
                self.slope.push(scaled(2, input));
            }
            Cube => {
                self.slope.push(scaled(3, square(&self.input)));
                self.value.push(scaled(inverse(3), coefficient(&self.slope, &self.input, k)));
            }
            Root => {
                if k == 0 {
                    // Every point of the curve slope² = 1 + t² but one has this form.
                    let half = inverse(times(2, free));
                    let (t, slope) = (times(minus(1, times(free, free)), half), times(plus(1, times(free, free)), half));
                    let moved = times(input.1, inverse(slope));
                    self.inner.push((t, moved));
                    self.slope.push((slope, times(times(t, moved), inverse(slope))));
                } else {
                    // slope · t′ = input′ and slope² = 1 + t², order by order.
                    let known = sum((1..k).map(|i| scaled(i as u64, product(self.inner[i], self.slope[k - i]))));
                    let left = difference(scaled(k as u64, input), known);
                    self.inner.push(quotient(left, scaled(k as u64, self.slope[0])));
                    let known = sum((1..k).map(|i| product(self.slope[i], self.slope[k - i])));
                    let left = difference(square(&self.inner), known);
                    self.slope.push(quotient(left, scaled(2, self.slope[0])));
                }
                let squares: Vec<_> = (0..=k).map(|i| coefficient(&self.inner, &self.inner, i)).collect();
                let cube = coefficient(&squares, &self.inner, k);
                self.value.push(add(self.inner[k], scaled(inverse(3), cube)));
            }
            Tangent | Logistic | Exponential => {
                let slope = |value: Number, square: Number| match activation {
                    Tangent => (minus(one, square.0), minus(0, square.1)),
                    Logistic => (minus(value.0, square.0), minus(value.1, square.1)),
                    _ => value,
                };
                let value = if k == 0 {
                    let steep = slope((free, 0), product((free, 0), (free, 0))).0;
                    (free, times(steep, input.1))
                } else {
                    let terms = (0..k).map(|i| scaled((k - i) as u64, product(self.slope[i], self.input[k - i])));
                    scaled(inverse(k as u64), sum(terms))
                };
                self.value.push(value);
                self.slope.push(slope(value, square(&self.value)));
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Shape {
    inputs: usize,
    width: usize,
    examples: usize,
    outputs: usize,
}

impl Shape {
    /// The weights that the training set sees.
    fn seen(self) -> usize {
        self.width * (self.inputs.min(self.examples) + self.outputs)
    }

    /// The number for a linear network with one output.
    fn linear(self) -> usize {
        let inputs = self.inputs.min(self.examples);
        let units = self.width.min(inputs);
        units * (inputs + 1) - units * (units - 1) / 2
    }
}

/// The training set and the start.
struct Problem {
    shape: Shape,
    activation: Activation,
    inputs: Vec<Vec<u64>>,
    labels: Vec<Vec<u64>>,
    free: Vec<Vec<u64>>,
    /// The weights of each hidden unit: first those of its inputs, then those of the outputs.
    weights: Vec<Vec<Number>>,
}

impl Problem {
    fn random(shape: Shape, activation: Activation) -> Self {
        let seed = shape.inputs * 1000 + shape.width * 100 + shape.examples * 10 + shape.outputs;
        let mut rng = Rng::new(SEED + seed as u64);
        let mut table = |rows: usize, columns: usize| -> Vec<Vec<u64>> {
            (0..rows).map(|_| (0..columns).map(|_| random(&mut rng)).collect()).collect()
        };
        Problem {
            shape,
            activation,
            inputs: table(shape.examples, shape.inputs),
            labels: table(shape.examples, shape.outputs),
            free: table(shape.width, shape.examples),
            weights: table(shape.width, shape.inputs + shape.outputs)
                .into_iter()
                .map(|row| row.into_iter().map(|x| (x, 0)).collect())
                .collect(),
        }
    }

    /// The derivatives of the first `count` time derivatives of the loss under gradient flow, up to
    /// factors, along the direction that is stored in the weights.
    fn flow(&self, count: usize) -> Vec<u64> {
        let Shape { inputs, outputs, .. } = self.shape;
        let mut weights: Vec<Vec<Vec<Number>>> = self.weights.iter().map(|unit| unit.iter().map(|&w| vec![w]).collect()).collect();
        let mut units = vec![vec![Unit::default(); self.inputs.len()]; weights.len()];
        let mut errors = vec![vec![Vec::new(); outputs]; self.inputs.len()];
        let mut pulls = vec![vec![Vec::new(); self.inputs.len()]; weights.len()];
        let mut found = Vec::new();
        for k in 0..count {
            for (j, row) in units.iter_mut().enumerate() {
                for (i, unit) in row.iter_mut().enumerate() {
                    let input = sum((0..inputs).map(|l| scaled(self.inputs[i][l], weights[j][l][k])));
                    unit.extend(self.activation, input, self.free[j][i]);
                }
            }
            let mut loss = 0;
            for (i, error) in errors.iter_mut().enumerate() {
                for (o, error) in error.iter_mut().enumerate() {
                    let output = sum((0..units.len()).map(|j| coefficient(&weights[j][inputs + o], &units[j][i].value, k)));
                    let label = if k == 0 { self.labels[i][o] } else { 0 };
                    error.push((minus(output.0, label), output.1));
                    loss = plus(loss, coefficient(error, error, k).1);
                }
            }
            found.push(loss);
            let step = minus(0, inverse(k as u64 + 1));
            for (j, unit) in weights.iter_mut().enumerate() {
                for (i, error) in errors.iter().enumerate() {
                    pulls[j][i].push(sum((0..outputs).map(|o| coefficient(&error[o], &unit[inputs + o], k))));
                }
                let turned: Vec<_> = (0..errors.len())
                    .map(|i| coefficient(&pulls[j][i], &units[j][i].slope, k))
                    .collect();
                for (l, weight) in unit.iter_mut().enumerate() {
                    let slope = if l < inputs {
                        sum(turned.iter().zip(&self.inputs).map(|(&pull, x)| scaled(x[l], pull)))
                    } else {
                        sum((0..errors.len()).map(|i| coefficient(&errors[i][l - inputs], &units[j][i].value, k)))
                    };
                    weight.push(scaled(step, slope));
                }
            }
        }
        found
    }

    /// The derivatives of the losses after 0, 1, … steps of gradient descent, for the activations that
    /// are polynomials. The learning rate is one, which is no restriction because the data are arbitrary.
    fn descent(&self, count: usize) -> Vec<u64> {
        let Shape { inputs, outputs, .. } = self.shape;
        let mut weights = self.weights.clone();
        let mut found = Vec::new();
        for _ in 0..count {
            let units: Vec<Vec<Unit>> = weights
                .iter()
                .map(|unit| {
                    let evaluated = |x: &Vec<u64>| {
                        let mut result = Unit::default();
                        result.extend(self.activation, sum((0..inputs).map(|l| scaled(x[l], unit[l]))), 0);
                        result
                    };
                    self.inputs.iter().map(evaluated).collect()
                })
                .collect();
            let mut loss = 0;
            let mut next = weights.clone();
            for (i, x) in self.inputs.iter().enumerate() {
                for o in 0..outputs {
                    let output = sum((0..units.len()).map(|j| product(weights[j][inputs + o], units[j][i].value[0])));
                    let error = (minus(output.0, self.labels[i][o]), output.1);
                    loss = plus(loss, times(2, times(error.0, error.1)));
                    let back = (minus(0, error.0), minus(0, error.1));
                    for (j, unit) in next.iter_mut().enumerate() {
                        unit[inputs + o] = add(unit[inputs + o], product(back, units[j][i].value[0]));
                        let turned = product(product(back, weights[j][inputs + o]), units[j][i].slope[0]);
                        for (weight, &x) in unit.iter_mut().zip(x) {
                            *weight = add(*weight, scaled(x, turned));
                        }
                    }
                }
            }
            found.push(loss);
            weights = next;
        }
        found
    }

    fn rank(mut self, curve: fn(&Problem, usize) -> Vec<u64>) -> usize {
        let each = self.shape.inputs + self.shape.outputs;
        let count = self.shape.width * each + 3;
        let mut columns = Vec::new();
        for j in 0..self.shape.width {
            for l in 0..each {
                self.weights[j][l].1 = 1;
                columns.push(curve(&self, count));
                self.weights[j][l].1 = 0;
            }
        }
        rank(columns)
    }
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
    let shape = |(inputs, width, examples, outputs)| Shape {
        inputs,
        width,
        examples,
        outputs,
    };
    let nonlinear = [Square, Cube, Tangent, Logistic, Exponential];
    for sizes in [(2, 4, 1, 1), (2, 4, 5, 1)] {
        let (d, m, n, _) = sizes;
        let shape = shape(sizes);
        let name = |activation: Activation| {
            format!(
                "{}, *d* = {d}, *m* = {m}, *n* = {n}: independent numbers in the loss curve",
                activation.name()
            )
        };
        exactly(name(Linear), Problem::random(shape, Linear).rank(Problem::flow), shape.linear());
        for activation in nonlinear {
            exactly(
                name(activation),
                Problem::random(shape, activation).rank(Problem::flow),
                shape.seen(),
            );
        }
    }
    for outputs in 1..=2 {
        let mut cases = Vec::new();
        for inputs in 1..=3 {
            for width in 1..=3 {
                for examples in 1..=4 {
                    cases.extend(nonlinear.map(|activation| (shape((inputs, width, examples, outputs)), activation)));
                }
            }
        }
        let full = each(cases.len() as u64, |i| {
            let (shape, activation) = cases[i as usize];
            let flow = Problem::random(shape, activation).rank(Problem::flow) == shape.seen();
            let polynomial = matches!(activation, Square | Cube);
            (
                flow,
                polynomial.then(|| Problem::random(shape, activation).rank(Problem::descent) == shape.seen()),
            )
        });
        let text = |rule, count| {
            format!("{rule}, *c* = {outputs}: cases in which the loss curve depends on all weights that the data see, of {count}")
        };
        exactly(
            text("gradient flow", full.len()),
            full.iter().filter(|(flow, _)| *flow).count(),
            full.len(),
        );
        let steps: Vec<bool> = full.iter().filter_map(|(_, steps)| *steps).collect();
        exactly(
            text("gradient descent", steps.len()),
            steps.iter().filter(|&&all| all).count(),
            steps.len(),
        );
    }
    let count = |cases: Vec<(Shape, Activation)>, lost: usize| {
        let right = each(cases.len() as u64, |i| {
            let (shape, activation) = cases[i as usize];
            Problem::random(shape, activation).rank(Problem::flow) + lost == shape.seen()
        });
        (right.iter().filter(|&&right| right).count(), right.len())
    };
    let square = (1..=5).flat_map(|inputs| (1..=2).map(move |width| (inputs, width, inputs, 1)));
    let (full, all) = count(square.map(|sizes| (shape(sizes), Root)).collect(), 0);
    exactly(
        format!(
            "gradient flow, {}, *n* = *d*: cases in which the loss curve depends on all weights, of {all}",
            Root.name()
        ),
        full,
        all,
    );
    let sizes = (1..=3).flat_map(|inputs| (1..=3).map(move |width| (inputs, width, 1, 3)));
    let cases = sizes.flat_map(|sizes| nonlinear.map(|activation| (shape(sizes), activation)));
    let (right, all) = count(cases.collect(), 1);
    exactly(
        format!(
            "gradient flow, *c* = 3, *n* = 1: cases in which the loss curve depends on one number less than the data see weights, of {all}"
        ),
        right,
        all,
    );
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exponential_of_a_line_has_the_right_series() {
        let mut unit = Unit::default();
        for input in [(5, 1), (3, 0), (0, 0), (0, 0)] {
            unit.extend(Exponential, input, 7);
        }
        // 7 exp(3 t) = 7 + 21 t + 63/2 t² + 63/2 t³ + …, and its derivative in the start of the line is itself.
        let half = times(63, inverse(2));
        assert_eq!(unit.value, vec![(7, 7), (21, 21), (half, half), (half, half)]);
    }

    #[test]
    fn the_slope_and_the_value_of_the_last_activation_agree() {
        let mut unit = Unit::default();
        for input in [(5, 1), (3, 4), (2, 0), (9, 7), (1, 0)] {
            unit.extend(Root, input, 7);
        }
        for k in 0..5 {
            let one = (u64::from(k == 0), 0);
            let squares = |x: &[Number]| coefficient(x, x, k);
            assert_eq!(squares(&unit.slope), add(one, squares(&unit.inner)));
            // The derivative of the value is the slope times the derivative of the input.
            if k > 0 {
                let chain = sum((1..=k).map(|i| scaled(i as u64, product(unit.input[i], unit.slope[k - i]))));
                assert_eq!(scaled(k as u64, unit.value[k]), chain);
            }
        }
    }

    #[test]
    fn one_example_and_a_linear_network_need_two_numbers() {
        let shape = Shape {
            inputs: 1,
            width: 3,
            examples: 1,
            outputs: 1,
        };
        assert_eq!(Problem::random(shape, Linear).rank(Problem::flow), 2);
        assert_eq!(Problem::random(shape, Square).rank(Problem::flow), 6);
    }
}
