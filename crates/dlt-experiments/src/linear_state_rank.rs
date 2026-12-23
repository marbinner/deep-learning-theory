//! How many numbers the rest of the loss curve of a two-layer linear network depends on: the rank of
//! the derivatives of the loss in the weights, in exact arithmetic.

use dlt_figures::rng::Rng;

use crate::search_by_width::each;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 9241;
/// The prime modulus of the arithmetic, 2⁶¹ − 1.
const PRIME: u64 = (1 << 61) - 1;

pub static EXPERIMENT: Experiment = Experiment {
    id: "numbers-that-a-linear-network-needs",
    title: "The numbers that the loss curve of a two-layer linear network depends on",
    method: "A linear network with *d* inputs, *m* hidden units and *c* outputs is trained on the squared loss. The \
             second moments of the data and the starting weights are drawn at random from the integers modulo the prime \
             2⁶¹ − 1, and all sums and products are exact in this field. For gradient flow the time derivatives of the \
             loss at the start are computed from the power series of the weights, together with their derivatives in \
             every weight. For gradient descent the losses after each step take their place. The rank of \
             the matrix of these derivatives is the number of independent numbers of the start that the loss \
             curve depends on near this start. There are three more rows than the state has entries. A rank modulo a prime can \
             only be too small, and at random points it is so with a negligible probability. The shapes are all \
             those with at most three inputs and three outputs and widths up to *c* + *d* + 1, and a few larger ones. For widths \
             below the larger of *c* and *d* the theorem makes no claim. There the comparison is with the same formula, \
             in which the rotations of the outputs count with the dimension of their orbits.",
    file: file!(),
    run,
};

pub(crate) fn times(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % PRIME as u128) as u64
}

pub(crate) fn plus(a: u64, b: u64) -> u64 {
    (a + b) % PRIME
}

pub(crate) fn minus(a: u64, b: u64) -> u64 {
    (a + PRIME - b) % PRIME
}

pub(crate) fn inverse(a: u64) -> u64 {
    let (mut base, mut power, mut result) = (a, PRIME - 2, 1);
    while power > 0 {
        if power & 1 == 1 {
            result = times(result, base);
        }
        base = times(base, base);
        power >>= 1;
    }
    result
}

/// A random element of the field.
pub(crate) fn random(rng: &mut Rng) -> u64 {
    let mut half = || (rng.uniform() * (1u64 << 30) as f64) as u64;
    ((half() << 30) + half()) % PRIME
}

/// A matrix with the derivatives of its entries along one direction.
#[derive(Clone)]
struct Matrix {
    rows: usize,
    columns: usize,
    entries: Vec<(u64, u64)>,
}

impl Matrix {
    fn zero(rows: usize, columns: usize) -> Self {
        Matrix {
            rows,
            columns,
            entries: vec![(0, 0); rows * columns],
        }
    }

    fn random(rows: usize, columns: usize, rng: &mut Rng) -> Self {
        let entries = (0..rows * columns).map(|_| (random(rng), 0)).collect();
        Matrix { rows, columns, entries }
    }

    fn transposed(&self) -> Self {
        let mut result = Matrix::zero(self.columns, self.rows);
        for i in 0..self.rows {
            for j in 0..self.columns {
                result.entries[j * self.rows + i] = self.entries[i * self.columns + j];
            }
        }
        result
    }

    /// Adds the product of two matrices.
    fn add_product(&mut self, left: &Matrix, right: &Matrix) {
        for i in 0..left.rows {
            for k in 0..left.columns {
                let (a, da) = left.entries[i * left.columns + k];
                for j in 0..right.columns {
                    let (b, db) = right.entries[k * right.columns + j];
                    let entry = &mut self.entries[i * self.columns + j];
                    entry.0 = plus(entry.0, times(a, b));
                    entry.1 = plus(entry.1, plus(times(da, b), times(a, db)));
                }
            }
        }
    }

    fn scaled(mut self, factor: u64) -> Self {
        for entry in &mut self.entries {
            *entry = (times(entry.0, factor), times(entry.1, factor));
        }
        self
    }

    fn combined(mut self, other: &Matrix, rule: fn(u64, u64) -> u64) -> Self {
        for (entry, more) in self.entries.iter_mut().zip(&other.entries) {
            *entry = (rule(entry.0, more.0), rule(entry.1, more.1));
        }
        self
    }

    /// The derivative of the sum of the products of the entries.
    fn paired(&self, other: &Matrix) -> u64 {
        let pairs = self.entries.iter().zip(&other.entries);
        pairs.fold(0, |sum, (x, y)| plus(sum, plus(times(x.0, y.1), times(x.1, y.0))))
    }
}

/// The training set and the start.
struct Problem {
    second_moment: Matrix,
    cross_moment: Matrix,
    first: Matrix,
    second: Matrix,
}

impl Problem {
    fn random(shape: Shape, whitened: bool, rng: &mut Rng) -> Self {
        let Shape { inputs, width, outputs } = shape;
        let draw = Matrix::random(inputs, inputs, rng);
        let mut second_moment = draw.clone().combined(&draw.transposed(), plus);
        if whitened {
            for i in 0..inputs {
                for j in 0..inputs {
                    second_moment.entries[i * inputs + j].0 = u64::from(i == j);
                }
            }
        }
        Problem {
            second_moment,
            cross_moment: Matrix::random(outputs, inputs, rng),
            first: Matrix::random(width, inputs, rng),
            second: Matrix::random(outputs, width, rng),
        }
    }

    /// The derivatives of the first `count` time derivatives of the loss under gradient flow, up to
    /// factors, along the direction that is stored in the weights.
    fn flow(&self, count: usize) -> Vec<u64> {
        let half = inverse(2);
        let (mut first, mut second) = (vec![self.first.clone()], vec![self.second.clone()]);
        let (mut products, mut moved, mut pull) = (Vec::<Matrix>::new(), Vec::<Matrix>::new(), Vec::<Matrix>::new());
        let mut found = Vec::new();
        for k in 0..count {
            let mut product = Matrix::zero(self.second.rows, self.first.columns);
            for i in 0..=k {
                product.add_product(&second[i], &first[k - i]);
            }
            let mut image = Matrix::zero(product.rows, product.columns);
            image.add_product(&product, &self.second_moment);
            let target = if k == 0 {
                self.cross_moment.clone()
            } else {
                Matrix::zero(product.rows, product.columns)
            };
            pull.push(target.combined(&image, minus));
            products.push(product);
            moved.push(image);
            let square = (0..=k).fold(0, |sum, i| plus(sum, moved[i].paired(&products[k - i])));
            found.push(minus(times(half, square), self.cross_moment.paired(&products[k])));
            let mut next_first = Matrix::zero(self.first.rows, self.first.columns);
            let mut next_second = Matrix::zero(self.second.rows, self.second.columns);
            for i in 0..=k {
                next_first.add_product(&second[i].transposed(), &pull[k - i]);
                next_second.add_product(&pull[k - i], &first[i].transposed());
            }
            let factor = inverse(k as u64 + 1);
            first.push(next_first.scaled(factor));
            second.push(next_second.scaled(factor));
        }
        found
    }

    /// The derivatives of the losses after 0, 1, … steps of gradient descent. The learning rate is
    /// one, which is no restriction because the data are arbitrary.
    fn descent(&self, count: usize) -> Vec<u64> {
        let half = inverse(2);
        let (mut first, mut second) = (self.first.clone(), self.second.clone());
        let mut found = Vec::new();
        for _ in 0..count {
            let mut product = Matrix::zero(second.rows, first.columns);
            product.add_product(&second, &first);
            let mut image = Matrix::zero(product.rows, product.columns);
            image.add_product(&product, &self.second_moment);
            found.push(minus(times(half, image.paired(&product)), self.cross_moment.paired(&product)));
            let pull = self.cross_moment.clone().combined(&image, minus);
            let back = second.transposed();
            second.add_product(&pull, &first.transposed());
            first.add_product(&back, &pull);
        }
        found
    }
}

#[derive(Clone, Copy)]
struct Shape {
    inputs: usize,
    width: usize,
    outputs: usize,
}

impl Shape {
    /// The number of the theorem for gradient flow.
    fn predicted(self) -> usize {
        let both = self.inputs + self.outputs;
        let units = self.width.min(both - 1);
        let more = self.outputs.saturating_sub(self.inputs);
        let turned = self.width.min(more.saturating_sub(1));
        units * both - units * (units - 1) / 2 - (turned * more - turned * (turned + 1) / 2)
    }

    /// The number of the theorem for gradient descent.
    fn predicted_for_steps(self) -> usize {
        let seen = self.width >= self.inputs + self.outputs && self.inputs * self.outputs >= 2;
        self.predicted() + usize::from(seen)
    }

    fn rank(self, whitened: bool, curve: fn(&Problem, usize) -> Vec<u64>) -> usize {
        let both = self.inputs + self.outputs;
        let count = both * (both + 1) / 2 + 3;
        let seed = SEED + (100 * self.inputs + 10 * self.width + self.outputs) as u64;
        let mut problem = Problem::random(self, whitened, &mut Rng::new(seed));
        let mut columns = Vec::new();
        for i in 0..self.width * both {
            let entry = |problem: &mut Problem, value| {
                let split = self.width * self.inputs;
                if i < split {
                    problem.first.entries[i].1 = value;
                } else {
                    problem.second.entries[i - split].1 = value;
                }
            };
            entry(&mut problem, 1);
            columns.push(curve(&problem, count));
            entry(&mut problem, 0);
        }
        rank(columns)
    }
}

pub(crate) fn rank(mut rows: Vec<Vec<u64>>) -> usize {
    let mut found = 0;
    for column in 0..rows[0].len() {
        let Some(pivot) = (found..rows.len()).find(|&i| rows[i][column] != 0) else {
            continue;
        };
        rows.swap(found, pivot);
        let (upper, lower) = rows.split_at_mut(found + 1);
        let pivot = &upper[found];
        let scale = inverse(pivot[column]);
        for row in lower {
            let factor = times(row[column], scale);
            for (x, y) in row.iter_mut().zip(pivot) {
                *x = minus(*x, times(factor, *y));
            }
        }
        found += 1;
        if found == rows.len() {
            break;
        }
    }
    found
}

fn run() -> Vec<Finding> {
    let mut found = Vec::new();
    let exactly = |name: String, value: usize, expected: usize| Finding {
        name,
        value: value as f64,
        expected: Expected::Near {
            value: expected as f64,
            within: 0.0,
        },
    };
    let shape = |inputs, width, outputs| Shape { inputs, width, outputs };
    let shown = [(2, 2, 2), (2, 3, 2), (2, 4, 2), (2, 5, 2), (3, 5, 1), (3, 6, 3), (1, 5, 4)];
    let ranks = each(shown.len() as u64, |i| {
        let (inputs, width, outputs) = shown[i as usize];
        let shape = shape(inputs, width, outputs);
        (shape.rank(false, Problem::flow), shape.rank(false, Problem::descent))
    });
    for ((inputs, width, outputs), (flow, steps)) in shown.into_iter().zip(ranks) {
        let shape = shape(inputs, width, outputs);
        let name = |rule| format!("{rule}, *d* = {inputs}, *c* = {outputs}, *m* = {width}: independent numbers in the loss curve");
        found.push(exactly(name("gradient flow"), flow, shape.predicted()));
        found.push(exactly(name("gradient descent"), steps, shape.predicted_for_steps()));
    }
    let mut shapes = Vec::new();
    for inputs in 1..=3 {
        for outputs in 1..=3 {
            shapes.extend((1..=inputs + outputs + 1).map(|width| shape(inputs, width, outputs)));
        }
    }
    let agree = each(shapes.len() as u64, |i| {
        let shape = shapes[i as usize];
        let flow = shape.rank(false, Problem::flow) == shape.predicted();
        let steps = shape.rank(false, Problem::descent) == shape.predicted_for_steps();
        (shape.width >= shape.inputs.max(shape.outputs), flow, steps)
    });
    for (covered, text) in [(true, "at least"), (false, "less than")] {
        let part: Vec<_> = agree.iter().filter(|(wide, ..)| *wide == covered).collect();
        let name = |rule| {
            format!(
                "{rule}: shapes with *m* {text} the larger of *c* and *d* for which the count is as predicted, of {}",
                part.len()
            )
        };
        found.push(exactly(
            name("gradient flow"),
            part.iter().filter(|(_, flow, _)| *flow).count(),
            part.len(),
        ));
        found.push(exactly(
            name("gradient descent"),
            part.iter().filter(|(.., steps)| *steps).count(),
            part.len(),
        ));
    }
    let white = shape(4, 5, 1);
    found.push(exactly(
        "gradient flow, *d* = 4, *c* = 1, *m* = 5, whitened inputs: independent numbers in the loss curve".into(),
        white.rank(true, Problem::flow),
        white.predicted() - 3,
    ));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverses_are_inverses() {
        for a in [2, 3, 12_345_678_901] {
            assert_eq!(times(a, inverse(a)), 1);
        }
    }

    #[test]
    fn the_rank_of_a_product_is_that_of_its_factors() {
        assert_eq!(rank(vec![vec![1, 2, 3], vec![2, 4, 6], vec![1, 0, 1]]), 2);
    }

    #[test]
    fn one_input_and_one_output_need_two_numbers() {
        let shape = Shape {
            inputs: 1,
            width: 3,
            outputs: 1,
        };
        assert_eq!(shape.rank(false, Problem::flow), 2);
        assert_eq!(shape.rank(false, Problem::descent), 2);
    }
}
