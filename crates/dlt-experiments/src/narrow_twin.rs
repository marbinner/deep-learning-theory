//! Narrow networks that repeat the training run of a wide one: a few of its units with new weights.

use std::thread;

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "narrow-twin-of-a-wide-network",
    title: "Narrow networks that repeat the training run of a wide one",
    method: "Three kinds of networks are trained by SGD on the squared loss with momentum 0.5 and weight decay 0.001. The \
             first are networks with two hidden layers of 500, 1000 or 2000 units with the ReLU on 4 inputs, for 6 steps \
             with batches of 2 of 4 examples. The second is a recurrent network with 1000 units and the hyperbolic \
             tangent on sequences of 3 vectors, for 4 steps with batches of 2 of 4 sequences. The third is a transformer \
             with one block, one head, layers of 600, 300, 300 and 600 units and normalizations by the root mean square \
             without gains, for 4 steps with one of 3 sequences of 2 tokens. The learning rate is 0.3 for the matrices \
             between units, 0.3 times the width for the weights from the input, the embeddings and the biases, and 0.3 \
             divided by the width for the weights to the output. The program records all sums over units and all products \
             with a matrix in the run. It then chooses units and weights for them by an elimination that keeps all sums \
             and the ranks of the arguments of each matrix, and computes new matrices from the formula of the proof. Each \
             weight is moved into the network. The result has fewer units, and with the hyperbolic tangent each unit has \
             its own factor in the activation. It is trained by the same program as the wide network, with the learning \
             rates and the divisors of the wide one. The findings compare all predictions during the training, for the \
             first kind also those on 5 new inputs at the end, the weights at the end and the signals inside the units. \
             For comparison one random network with the same numbers of units is trained, with the learning rates and \
             divisors for its own width.",
    file: file!(),
    run,
};

/// A matrix, stored by columns.
#[derive(Clone)]
pub(crate) struct Matrix {
    pub(crate) rows: usize,
    pub(crate) data: Vec<f64>,
}

impl Matrix {
    pub(crate) fn zeros(rows: usize, columns: usize) -> Matrix {
        Matrix {
            rows,
            data: vec![0.0; rows * columns],
        }
    }

    pub(crate) fn from_fn(rows: usize, columns: usize, entry: impl Fn(usize, usize) -> f64) -> Matrix {
        let mut matrix = Matrix::zeros(rows, columns);
        for j in 0..columns {
            for i in 0..rows {
                matrix.data[j * rows + i] = entry(i, j);
            }
        }
        matrix
    }

    pub(crate) fn columns(&self) -> usize {
        self.data.len() / self.rows
    }

    pub(crate) fn column(&self, j: usize) -> &[f64] {
        &self.data[j * self.rows..(j + 1) * self.rows]
    }

    pub(crate) fn column_mut(&mut self, j: usize) -> &mut [f64] {
        &mut self.data[j * self.rows..(j + 1) * self.rows]
    }

    pub(crate) fn at(&self, i: usize, j: usize) -> f64 {
        self.data[j * self.rows + i]
    }

    fn transposed(&self) -> Matrix {
        Matrix::from_fn(self.columns(), self.rows, |i, j| self.at(j, i))
    }
}

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub(crate) fn add(to: &mut [f64], factor: f64, from: &[f64]) {
    to.iter_mut().zip(from).for_each(|(t, f)| *t += factor * f);
}

/// The largest absolute value, or infinity if a value is not a number.
pub(crate) fn largest(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(
        0.0,
        |largest, value| if value.is_nan() { f64::INFINITY } else { largest.max(value.abs()) },
    )
}

/// The matrix as an orthogonal matrix times a triangular one, by reflections that take the longest column first.
pub(crate) struct Factored {
    /// The vectors of the reflections, each of length one.
    pub(crate) reflections: Vec<Vec<f64>>,
    /// The columns after the reflections.
    pub(crate) triangle: Matrix,
    /// The columns in the order in which they were taken.
    pub(crate) order: Vec<usize>,
}

impl Factored {
    pub(crate) fn new(mut matrix: Matrix, tolerance: f64) -> Factored {
        let (rows, columns) = (matrix.rows, matrix.columns());
        let mut order: Vec<usize> = (0..columns).collect();
        let mut reflections = Vec::new();
        let mut first = 0.0;
        for step in 0..rows.min(columns) {
            let length = |j: usize| matrix.column(j)[step..].iter().map(|x| x * x).sum::<f64>();
            let (best, square) = (step..columns)
                .map(|at| (at, length(order[at])))
                .fold((step, -1.0), |a, b| if b.1 > a.1 { b } else { a });
            let size = square.sqrt();
            if step == 0 {
                first = size;
            }
            if size <= tolerance * first {
                break;
            }
            order.swap(step, best);
            let mut vector = vec![0.0; rows];
            vector[step..].copy_from_slice(&matrix.column(order[step])[step..]);
            vector[step] += if vector[step] < 0.0 { -size } else { size };
            let scale = dot(&vector, &vector).sqrt();
            vector.iter_mut().for_each(|v| *v /= scale);
            for &j in &order[step..] {
                reflect(&vector, matrix.column_mut(j));
            }
            reflections.push(vector);
        }
        Factored {
            reflections,
            triangle: matrix,
            order,
        }
    }

    pub(crate) fn rank(&self) -> usize {
        self.reflections.len()
    }

    /// The orthogonal matrix applied to a vector.
    pub(crate) fn rotate(&self, vector: &mut [f64]) {
        self.reflections.iter().rev().for_each(|r| reflect(r, vector));
    }

    /// An orthonormal basis of the vectors that are orthogonal to all columns.
    pub(crate) fn complement(&self) -> Matrix {
        let rows = self.triangle.rows;
        let mut basis = Matrix::zeros(rows, rows - self.rank());
        for j in 0..basis.columns() {
            let column = basis.column_mut(j);
            column[self.rank() + j] = 1.0;
            self.rotate(column);
        }
        basis
    }

    /// The shortest vector whose products with the columns are `products`, if there is one.
    pub(crate) fn with_products(&self, products: &[f64]) -> Vec<f64> {
        let mut vector = vec![0.0; self.triangle.rows];
        for i in 0..self.rank() {
            let column = self.triangle.column(self.order[i]);
            vector[i] = (products[self.order[i]] - dot(&column[..i], &vector[..i])) / column[i];
        }
        self.rotate(&mut vector);
        vector
    }
}

fn reflect(unit: &[f64], vector: &mut [f64]) {
    let product = dot(unit, vector);
    add(vector, -2.0 * product, unit);
}

/// Moves the weights along the vectors of the basis, one after the other, until each has made one weight zero. The sum
/// of the costs of the weights never grows, so that no weight becomes very large.
fn eliminate(weights: &mut [f64], costs: &[f64], mut basis: Matrix) {
    for step in 0..basis.columns() {
        let direction = basis.column(step).to_vec();
        let sign = if dot(&direction, costs) >= 0.0 { 1.0 } else { -1.0 };
        let (out, length) = direction
            .iter()
            .enumerate()
            .filter(|&(j, &z)| weights[j] > 0.0 && sign * z > 1e-14)
            .map(|(j, &z)| (j, weights[j] / (sign * z)))
            .fold((0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
        if length.is_infinite() {
            continue;
        }
        for (weight, z) in weights.iter_mut().zip(&direction) {
            *weight = (*weight - length * sign * z).max(0.0);
        }
        weights[out] = 0.0;
        // Turn the vectors that are left and this one such that only this one moves the weight that is now zero.
        for j in step + 1..basis.columns() {
            let (this, other) = (basis.at(out, step), basis.at(out, j));
            let size = this.hypot(other);
            let (cos, sin) = (this / size, other / size);
            for i in 0..basis.rows {
                let (a, b) = (basis.at(i, step), basis.at(i, j));
                basis.data[step * basis.rows + i] = cos * a + sin * b;
                basis.data[j * basis.rows + i] = cos * b - sin * a;
            }
        }
    }
}

/// Weights on few units with the same sums as the old weights on all units. `values` has a column for each sum. The
/// units in `reserved` keep at least half of their weight.
pub(crate) fn few_units(values: &Matrix, old: &[f64], reserved: &[usize]) -> Vec<(usize, f64)> {
    let (units, sums) = (values.rows, values.columns());
    let scaled = Matrix::from_fn(units, sums, |j, r| {
        let size = values.column(r).iter().map(|v| v * v).sum::<f64>().sqrt();
        if size > 0.0 { values.at(j, r) / size } else { 0.0 }
    });
    let mut held = vec![0.0; units];
    reserved.iter().for_each(|&j| held[j] = 0.5 * old[j]);
    let totals: Vec<f64> = (0..sums).map(|r| dot(scaled.column(r), old)).collect();
    let mut kept: Vec<(usize, f64)> = (0..units).map(|j| (j, old[j] - held[j])).collect();
    loop {
        let groups = kept.len().min(2 * sums + 2);
        let mut sum = Matrix::zeros(groups, sums);
        for r in 0..sums {
            for (at, &(j, weight)) in kept.iter().enumerate() {
                sum.data[r * groups + at % groups] += weight * scaled.at(j, r);
            }
        }
        // The length of each row, and a little more for units that do nothing.
        let costs: Vec<f64> = (0..groups)
            .map(|at| 1e-6 + (0..sums).map(|r| sum.at(at, r).powi(2)).sum::<f64>().sqrt())
            .collect();
        let factored = Factored::new(sum, 1e-13);
        if factored.rank() == groups {
            break;
        }
        let mut weights = vec![1.0; groups];
        eliminate(&mut weights, &costs, factored.complement());
        let before = kept.len();
        kept = kept
            .iter()
            .enumerate()
            .map(|(at, &(j, weight))| (j, weight * weights[at % groups]))
            .filter(|k| k.1 > 0.0)
            .collect();
        if kept.len() == before {
            break;
        }
    }
    let mut weights = held;
    kept.iter().for_each(|&(j, weight)| weights[j] += weight);
    let mut kept: Vec<(usize, f64)> = weights.into_iter().enumerate().filter(|k| k.1 > 0.0).collect();
    // Correct the rounding errors of the sums.
    let part = Matrix::from_fn(kept.len(), sums, |at, r| scaled.at(kept[at].0, r));
    let factored = Factored::new(part.clone(), 1e-12);
    for _ in 0..3 {
        let weights: Vec<f64> = kept.iter().map(|k| k.1).collect();
        let missing: Vec<f64> = (0..sums).map(|r| totals[r] - dot(part.column(r), &weights)).collect();
        let change = factored.with_products(&missing);
        kept.iter_mut().zip(change).for_each(|(k, c)| k.1 += c);
    }
    kept
}

/// What a program starts from: the units of each type with their weights, the matrices between types, and the vectors.
#[derive(Clone)]
pub(crate) struct Start {
    pub(crate) weights: Vec<Vec<f64>>,
    /// For each type the units of the wide network that these are.
    pub(crate) units: Vec<Vec<usize>>,
    /// The type of the result, the type of the argument, and the entries.
    pub(crate) matrices: Vec<(usize, usize, Matrix)>,
    pub(crate) vectors: Vec<(usize, Vec<f64>)>,
}

/// Runs a program and records every sum over units and every product with a matrix.
pub(crate) struct Machine {
    pub(crate) start: Start,
    pub(crate) sums: Vec<(usize, Vec<f64>)>,
    /// For each matrix the arguments and the results of its products, then those of the products with its transpose.
    pub(crate) forward: Vec<Vec<[Vec<f64>; 2]>>,
    pub(crate) backward: Vec<Vec<[Vec<f64>; 2]>>,
}

impl Machine {
    pub(crate) fn new(start: &Start) -> Machine {
        let empty = vec![Vec::new(); start.matrices.len()];
        Machine {
            start: start.clone(),
            sums: Vec::new(),
            forward: empty.clone(),
            backward: empty,
        }
    }

    fn vector(&self, index: usize) -> Vec<f64> {
        self.start.vectors[index].1.clone()
    }

    /// The sum over the units of a type of the product of two vectors.
    fn sum(&mut self, kind: usize, a: &[f64], b: &[f64]) -> f64 {
        let product = pointwise(a, b, |a, b| a * b);
        let total = dot(&product, &self.start.weights[kind]);
        self.sums.push((kind, product));
        total
    }

    fn times(&mut self, matrix: usize, argument: &[f64]) -> Vec<f64> {
        let (to, from, entries) = &self.start.matrices[matrix];
        let mut result = vec![0.0; self.start.weights[*to].len()];
        for (j, (x, q)) in argument.iter().zip(&self.start.weights[*from]).enumerate() {
            add(&mut result, x * q, entries.column(j));
        }
        self.forward[matrix].push([argument.to_vec(), result.clone()]);
        result
    }

    fn transposed_times(&mut self, matrix: usize, argument: &[f64]) -> Vec<f64> {
        let (to, _, entries) = &self.start.matrices[matrix];
        let weighted = pointwise(argument, &self.start.weights[*to], |u, q| u * q);
        let result: Vec<f64> = (0..entries.columns()).map(|j| dot(entries.column(j), &weighted)).collect();
        self.backward[matrix].push([argument.to_vec(), result.clone()]);
        result
    }

    /// The narrow twin of the recorded run and the bound of the theorem on the number of its units.
    fn twin(&self) -> (Start, usize) {
        let sizes: Vec<usize> = self.start.weights.iter().map(Vec::len).collect();
        let first: Vec<usize> = (0..sizes.len()).map(|a| sizes[..a].iter().sum()).collect();
        let old = self.start.weights.concat();
        let pairs: usize = self.forward.iter().zip(&self.backward).map(|(f, b)| f.len() * b.len()).sum();
        let mut values = Matrix::zeros(old.len(), self.sums.len() + pairs);
        for (r, (kind, terms)) in self.sums.iter().enumerate() {
            values.column_mut(r)[first[*kind]..first[*kind] + sizes[*kind]].copy_from_slice(terms);
        }
        let mut at = self.sums.len();
        let mut reserved = Vec::new();
        let mut arguments = 0;
        for (m, (to, from, _)) in self.start.matrices.iter().enumerate() {
            for [u, v] in &self.backward[m] {
                for [x, y] in &self.forward[m] {
                    let column = values.column_mut(at);
                    (0..sizes[*to]).for_each(|i| column[first[*to] + i] += u[i] * y[i]);
                    (0..sizes[*from]).for_each(|j| column[first[*from] + j] -= v[j] * x[j]);
                    at += 1;
                }
            }
            for (kind, family) in [(*from, &self.forward[m]), (*to, &self.backward[m])] {
                // The columns are the units here, so the order of the factorization names units of full rank.
                let matrix = Matrix::from_fn(family.len(), sizes[kind], |s, j| family[s][0][j]);
                let factored = Factored::new(matrix, 1e-9);
                arguments += family.len();
                reserved.extend(factored.order[..factored.rank()].iter().map(|j| first[kind] + j));
            }
        }
        reserved.sort_unstable();
        reserved.dedup();
        let kept = few_units(&values, &old, &reserved);
        let units: Vec<Vec<(usize, f64)>> = (0..sizes.len())
            .map(|a| {
                let own = kept.iter().filter(|k| (first[a]..first[a] + sizes[a]).contains(&k.0));
                own.map(|&(j, weight)| (j - first[a], weight)).collect()
            })
            .collect();
        let matrices = self.start.matrices.iter().enumerate();
        let twin = Start {
            weights: units.iter().map(|kind| kind.iter().map(|k| k.1).collect()).collect(),
            units: units.iter().map(|kind| kind.iter().map(|k| k.0).collect()).collect(),
            matrices: matrices
                .map(|(m, &(to, from, _))| (to, from, new_matrix(&units[to], &units[from], &self.forward[m], &self.backward[m])))
                .collect(),
            vectors: Vec::new(),
        };
        let twin = Start {
            vectors: twin.restricted(&self.start.vectors),
            ..twin
        };
        (twin, self.sums.len() + pairs + arguments)
    }
}

/// The matrix between the kept units that has the recorded products, by the formula of the theorem.
pub(crate) fn new_matrix(to: &[(usize, f64)], from: &[(usize, f64)], forward: &[[Vec<f64>; 2]], backward: &[[Vec<f64>; 2]]) -> Matrix {
    let part = |units: &[(usize, f64)], family: &[[Vec<f64>; 2]], which: usize| {
        Matrix::from_fn(units.len(), family.len(), |at, s| {
            units[at].1.sqrt() * family[s][which][units[at].0]
        })
    };
    let (x, y) = (part(from, forward, 0), part(to, forward, 1));
    let (u, v) = (part(to, backward, 0), part(from, backward, 1));
    let (of_x, of_u) = (Factored::new(x, 1e-11), Factored::new(u, 1e-11));
    // Row i of the first part is the shortest vector with the products `y`. The second part repairs the transpose.
    let mut rows = Matrix::zeros(from.len(), to.len());
    let y = y.transposed();
    for i in 0..to.len() {
        rows.column_mut(i).copy_from_slice(&of_x.with_products(y.column(i)));
    }
    let mut result = rows.transposed();
    let v = v.transposed();
    let mut other = Matrix::zeros(to.len(), from.len());
    for j in 0..from.len() {
        other.column_mut(j).copy_from_slice(&of_u.with_products(v.column(j)));
    }
    // Take away from every row of the second part its share in the span of the arguments.
    let mut rows = other.transposed();
    for i in 0..to.len() {
        let row = rows.column_mut(i);
        of_x.reflections.iter().for_each(|r| reflect(r, row));
        row[..of_x.rank()].fill(0.0);
        of_x.rotate(row);
    }
    let other = rows.transposed();
    result.data.iter_mut().zip(&other.data).for_each(|(r, o)| *r += o);
    for (j, argument) in from.iter().enumerate() {
        for (entry, unit) in result.column_mut(j).iter_mut().zip(to) {
            *entry /= (unit.1 * argument.1).sqrt();
        }
    }
    result
}

fn pointwise(a: &[f64], b: &[f64], f: impl Fn(f64, f64) -> f64) -> Vec<f64> {
    a.iter().zip(b).map(|(&a, &b)| f(a, b)).collect()
}

impl Start {
    /// The parts of vectors of the wide network that belong to the units of this one.
    pub(crate) fn restricted(&self, vectors: &[(usize, Vec<f64>)]) -> Vec<(usize, Vec<f64>)> {
        vectors
            .iter()
            .map(|(kind, v)| (*kind, self.units[*kind].iter().map(|&j| v[j]).collect()))
            .collect()
    }

    /// The same network with the weight one on every unit: vectors and matrices take up the roots of the weights.
    pub(crate) fn ordinary(&self) -> Start {
        let roots: Vec<Vec<f64>> = self.weights.iter().map(|w| w.iter().map(|w| w.sqrt()).collect()).collect();
        Start {
            units: self.units.clone(),
            weights: self.weights.iter().map(|w| vec![1.0; w.len()]).collect(),
            matrices: self
                .matrices
                .iter()
                .map(|(to, from, a)| {
                    let entry = |i, j| roots[*to][i] * a.at(i, j) * roots[*from][j];
                    (*to, *from, Matrix::from_fn(a.rows, a.columns(), entry))
                })
                .collect(),
            vectors: self
                .vectors
                .iter()
                .map(|(kind, v)| (*kind, pointwise(v, &roots[*kind], |v, r| v * r)))
                .collect(),
        }
    }

    fn wide(widths: &[usize], matrices: Vec<(usize, usize, Matrix)>, vectors: Vec<(usize, Vec<f64>)>) -> Start {
        let weights = widths.iter().map(|&w| vec![1.0; w]).collect();
        Start {
            weights,
            units: widths.iter().map(|&w| (0..w).collect()).collect(),
            matrices,
            vectors,
        }
    }

    fn widths(&self) -> Vec<usize> {
        self.weights.iter().map(Vec::len).collect()
    }
}

/// The rule of training: gradient descent with momentum, and a decay of all weights by the same factor in each step.
#[derive(Clone, Copy)]
pub(crate) struct Rule {
    pub(crate) rate: f64,
    pub(crate) momentum: f64,
    pub(crate) decay: f64,
}

impl Rule {
    fn times(self, factor: f64) -> Rule {
        Rule {
            rate: factor * self.rate,
            ..self
        }
    }
}

/// A vector of trained weights, one for each unit of a type.
struct Weights {
    value: Vec<f64>,
    buffer: Vec<f64>,
}

impl Weights {
    pub(crate) fn new(value: Vec<f64>) -> Weights {
        Weights {
            buffer: vec![0.0; value.len()],
            value,
        }
    }

    fn step(&mut self, rule: Rule, gradient: &[f64]) {
        for ((value, buffer), g) in self.value.iter_mut().zip(&mut self.buffer).zip(gradient) {
            *buffer = rule.momentum * *buffer + g;
            *value = (1.0 - rule.decay) * *value - rule.rate * *buffer;
        }
    }
}

/// A trained matrix: a multiple of the one at the start and products of a column and a row, one for each use.
pub(crate) struct Trained {
    matrix: usize,
    to: usize,
    from: usize,
    start: f64,
    /// Column, row, and the factors in the matrix and in the buffer of the momentum.
    terms: Vec<(Vec<f64>, Vec<f64>, [f64; 2])>,
}

impl Trained {
    pub(crate) fn new(machine: &Machine, matrix: usize) -> Trained {
        let (to, from, _) = machine.start.matrices[matrix];
        Trained {
            matrix,
            to,
            from,
            start: 1.0,
            terms: Vec::new(),
        }
    }

    fn times(&self, machine: &mut Machine, argument: &[f64]) -> Vec<f64> {
        let mut result = machine.times(self.matrix, argument);
        result.iter_mut().for_each(|r| *r *= self.start);
        for (column, row, factor) in &self.terms {
            add(&mut result, factor[0] * machine.sum(self.from, row, argument), column);
        }
        result
    }

    fn transposed_times(&self, machine: &mut Machine, argument: &[f64]) -> Vec<f64> {
        let mut result = machine.transposed_times(self.matrix, argument);
        result.iter_mut().for_each(|r| *r *= self.start);
        for (column, row, factor) in &self.terms {
            add(&mut result, factor[0] * machine.sum(self.to, column, argument), row);
        }
        result
    }

    fn step(&mut self, rule: Rule, gradient: Vec<(Vec<f64>, Vec<f64>)>) {
        self.terms.iter_mut().for_each(|t| t.2[1] *= rule.momentum);
        self.terms
            .extend(gradient.into_iter().map(|(column, row)| (column, row, [0.0, 1.0])));
        self.terms
            .iter_mut()
            .for_each(|t| t.2[0] = (1.0 - rule.decay) * t.2[0] - rule.rate * t.2[1]);
        self.start *= 1.0 - rule.decay;
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Activation {
    Relu,
    Tanh,
}

impl Activation {
    /// The activation of units with a gain: `gain * f(input / gain)`, and its derivative in the input.
    fn apply(self, gain: &[f64], input: &[f64]) -> [Vec<f64>; 2] {
        match self {
            Activation::Relu => [
                input.iter().map(|h| h.max(0.0)).collect(),
                input.iter().map(|&h| if h > 0.0 { 1.0 } else { 0.0 }).collect(),
            ],
            Activation::Tanh => [
                pointwise(gain, input, |g, h| g * (h / g).tanh()),
                pointwise(gain, input, |g, h| 1.0 - (h / g).tanh().powi(2)),
            ],
        }
    }
}

/// What a network is trained on: inputs with labels, the steps, and inputs on which it is tried at the end.
#[derive(Clone)]
pub(crate) struct Task {
    /// The number of units of the wide network, by which the learning rates of the parts differ.
    pub(crate) width: f64,
    pub(crate) inputs: Vec<Vec<f64>>,
    pub(crate) labels: Vec<f64>,
    pub(crate) batches: Vec<Vec<usize>>,
    pub(crate) fresh: Vec<Vec<f64>>,
    pub(crate) rule: Rule,
    pub(crate) activation: Activation,
}

/// What a run of training gives: the predictions in their order and the weights at the end.
pub(crate) struct Run {
    pub(crate) predictions: Vec<f64>,
    pub(crate) vectors: Vec<Vec<f64>>,
    pub(crate) matrices: Vec<Trained>,
}

/// Trains a fully connected network with the squared loss. The predictions are those on every example when it is used
/// and then those on the fresh inputs at the end.
pub(crate) fn perceptron(machine: &mut Machine, task: &Task) -> Run {
    let layers = machine.start.weights.len();
    let inputs = task.inputs[0].len();
    let mut first: Vec<Weights> = (0..inputs).map(|i| Weights::new(machine.vector(i))).collect();
    let mut last = Weights::new(machine.vector(inputs));
    let mut biases: Vec<Weights> = (0..layers).map(|l| Weights::new(machine.vector(inputs + 1 + l))).collect();
    let gains: Vec<Vec<f64>> = (0..layers).map(|l| machine.vector(inputs + 1 + layers + l)).collect();
    let mut middle: Vec<Trained> = (0..layers - 1).map(|m| Trained::new(machine, m)).collect();
    let mut predictions = Vec::new();
    let mut forward = |machine: &mut Machine, x: &[f64], first: &[Weights], middle: &[Trained], biases: &[Weights], last: &Weights| {
        let mut signals: Vec<[Vec<f64>; 2]> = Vec::new();
        for l in 0..layers {
            let mut input = if l == 0 {
                let mut input = vec![0.0; gains[0].len()];
                first.iter().zip(x).for_each(|(w, x)| add(&mut input, *x, &w.value));
                input
            } else {
                middle[l - 1].times(machine, &signals[l - 1][0])
            };
            add(&mut input, 1.0, &biases[l].value);
            signals.push(task.activation.apply(&gains[l], &input));
        }
        let prediction = machine.sum(layers - 1, &last.value, &signals[layers - 1][0]);
        predictions.push(prediction);
        (prediction, signals)
    };
    for (step, batch) in task.batches.iter().enumerate() {
        let mut gradient_last = vec![0.0; last.value.len()];
        let mut gradient_first: Vec<Vec<f64>> = vec![vec![0.0; gains[0].len()]; inputs];
        let mut gradient_biases: Vec<Vec<f64>> = gains.iter().map(|g| vec![0.0; g.len()]).collect();
        let mut gradient_middle: Vec<Vec<(Vec<f64>, Vec<f64>)>> = vec![Vec::new(); layers - 1];
        for &example in batch {
            let x = &task.inputs[example];
            let (prediction, signals) = forward(machine, x, &first, &middle, &biases, &last);
            if step + 1 == task.batches.len() && task.fresh.is_empty() {
                continue;
            }
            let error = (prediction - task.labels[example]) / batch.len() as f64;
            add(&mut gradient_last, error, &signals[layers - 1][0]);
            let mut back: Vec<f64> = pointwise(&last.value, &signals[layers - 1][1], |w, d| error * w * d);
            for l in (0..layers).rev() {
                add(&mut gradient_biases[l], 1.0, &back);
                if l > 0 {
                    let below = middle[l - 1].transposed_times(machine, &back);
                    let below = pointwise(&below, &signals[l - 1][1], |b, d| b * d);
                    gradient_middle[l - 1].push((back, signals[l - 1][0].clone()));
                    back = below;
                }
            }
            gradient_first.iter_mut().zip(x).for_each(|(g, x)| add(g, *x, &back));
        }
        last.step(task.rule.times(1.0 / task.width), &gradient_last);
        first
            .iter_mut()
            .zip(&gradient_first)
            .for_each(|(w, g)| w.step(task.rule.times(task.width), g));
        biases
            .iter_mut()
            .zip(&gradient_biases)
            .for_each(|(w, g)| w.step(task.rule.times(task.width), g));
        middle.iter_mut().zip(gradient_middle).for_each(|(w, g)| w.step(task.rule, g));
    }
    for x in &task.fresh {
        forward(machine, x, &first, &middle, &biases, &last);
    }
    first.push(last);
    Run {
        predictions,
        vectors: first.into_iter().chain(biases).map(|w| w.value).collect(),
        matrices: middle,
    }
}

/// The random start of a fully connected network with the given numbers of units in the hidden layers.
pub(crate) fn perceptron_start(widths: &[usize], inputs: usize, seed: u64) -> Start {
    let mut rng = Rng::new(seed);
    let layers = widths.len();
    let mut normal = |count: usize, size: f64| -> Vec<f64> { (0..count).map(|_| size * rng.normal()).collect() };
    let mut vectors: Vec<(usize, Vec<f64>)> = (0..inputs).map(|_| (0, normal(widths[0], 1.0))).collect();
    vectors.push((layers - 1, normal(widths[layers - 1], 1.0 / widths[layers - 1] as f64)));
    vectors.extend((0..layers).map(|l| (l, normal(widths[l], 0.3))));
    vectors.extend((0..layers).map(|l| (l, vec![1.0; widths[l]])));
    let matrices = (1..layers)
        .map(|l| {
            let data = normal(widths[l] * widths[l - 1], 1.0 / (widths[l - 1] as f64).sqrt());
            (l, l - 1, Matrix { rows: widths[l], data })
        })
        .collect();
    Start::wide(widths, matrices, vectors)
}

/// Trains a recurrent network with one matrix that is used at every time. An input is a sequence of `TIMES` vectors, one
/// after the other, and the prediction is made after the last.
fn recurrent(machine: &mut Machine, task: &Task) -> Run {
    let inputs = task.inputs[0].len() / TIMES;
    let mut weights: Vec<Weights> = (0..inputs + 2).map(|i| Weights::new(machine.vector(i))).collect();
    let gain = machine.vector(inputs + 2);
    let mut matrix = Trained::new(machine, 0);
    let mut predictions = Vec::new();
    for batch in &task.batches {
        let mut gradients: Vec<Vec<f64>> = vec![vec![0.0; gain.len()]; inputs + 2];
        let mut terms = Vec::new();
        for &example in batch {
            let mut signals: Vec<[Vec<f64>; 2]> = Vec::new();
            for time in 0..TIMES {
                let mut input = weights[inputs].value.clone();
                for (i, x) in task.inputs[example][time * inputs..(time + 1) * inputs].iter().enumerate() {
                    add(&mut input, *x, &weights[i].value);
                }
                if time > 0 {
                    add(&mut input, 1.0, &matrix.times(machine, &signals[time - 1][0]));
                }
                signals.push(task.activation.apply(&gain, &input));
            }
            let prediction = machine.sum(0, &weights[inputs + 1].value, &signals[TIMES - 1][0]);
            predictions.push(prediction);
            let error = (prediction - task.labels[example]) / batch.len() as f64;
            add(&mut gradients[inputs + 1], error, &signals[TIMES - 1][0]);
            let mut back = pointwise(&weights[inputs + 1].value, &signals[TIMES - 1][1], |w, d| error * w * d);
            for time in (0..TIMES).rev() {
                add(&mut gradients[inputs], 1.0, &back);
                for (i, x) in task.inputs[example][time * inputs..(time + 1) * inputs].iter().enumerate() {
                    add(&mut gradients[i], *x, &back);
                }
                if time > 0 {
                    let below = matrix.transposed_times(machine, &back);
                    let below = pointwise(&below, &signals[time - 1][1], |b, d| b * d);
                    terms.push((back, signals[time - 1][0].clone()));
                    back = below;
                }
            }
        }
        for (i, (weight, gradient)) in weights.iter_mut().zip(&gradients).enumerate() {
            let factor = if i == inputs + 1 { 1.0 / task.width } else { task.width };
            weight.step(task.rule.times(factor), gradient);
        }
        matrix.step(task.rule, terms);
    }
    Run {
        predictions,
        vectors: weights.into_iter().map(|w| w.value).collect(),
        matrices: vec![matrix],
    }
}

const TIMES: usize = 3;

fn recurrent_start(width: usize, inputs: usize, seed: u64) -> Start {
    let mut rng = Rng::new(seed);
    let mut normal = |count: usize, size: f64| -> Vec<f64> { (0..count).map(|_| size * rng.normal()).collect() };
    let root = (width as f64).sqrt();
    let mut vectors: Vec<(usize, Vec<f64>)> = (0..inputs).map(|_| (0, normal(width, 1.0))).collect();
    vectors.extend([
        (0, normal(width, 0.3)),
        (0, normal(width, 1.0 / width as f64)),
        (0, vec![1.0; width]),
    ]);
    let matrix = Matrix {
        rows: width,
        data: normal(width * width, 1.2 / root),
    };
    Start::wide(&[width], vec![(0, 0, matrix)], vectors)
}

const TOKENS: usize = 5;
/// The number of tokens in a sequence.
const PLACES: usize = 2;
/// The types of units of the transformer.
const STREAM: usize = 0;
const QUERY: usize = 1;
const VALUE: usize = 2;
const HIDDEN: usize = 3;

/// The vector divided by its root mean square over `count` units, and that root.
fn normalized(machine: &mut Machine, vector: &[f64], count: f64) -> (Vec<f64>, f64) {
    let size = (machine.sum(STREAM, vector, vector) / count + 1e-6).sqrt();
    (vector.iter().map(|v| v / size).collect(), size)
}

/// The derivative in the argument of `normalized` from the derivative in its result.
fn normalized_back(machine: &mut Machine, back: &[f64], vector: &[f64], size: f64, count: f64) -> Vec<f64> {
    let share = machine.sum(STREAM, back, vector) / (count * size.powi(3));
    pointwise(back, vector, |b, v| b / size - share * v)
}

/// Trains a transformer with one block: attention with one head that looks back only, then a hidden layer with the
/// ReLU, each after a normalization and added to the stream. An input is a sequence of `PLACES` tokens, and the
/// label of a position is the one of the task for that example, multiplied by the next token less two.
fn transformer(machine: &mut Machine, task: &Task) -> Run {
    let count = task.width;
    let mut weights: Vec<Weights> = (0..TOKENS + PLACES + 2).map(|i| Weights::new(machine.vector(i))).collect();
    let (read, bias) = (TOKENS + PLACES, TOKENS + PLACES + 1);
    // Queries, keys, values, the way back from the values, into the hidden layer and out of it.
    let mut matrices: Vec<Trained> = (0..6).map(|m| Trained::new(machine, m)).collect();
    let mut predictions = Vec::new();
    for batch in &task.batches {
        let mut gradients: Vec<Vec<f64>> = weights.iter().map(|w| vec![0.0; w.value.len()]).collect();
        let mut terms: Vec<Vec<(Vec<f64>, Vec<f64>)>> = vec![Vec::new(); 6];
        for &example in batch {
            let tokens: Vec<usize> = task.inputs[example].iter().map(|t| *t as usize).collect();
            let start: Vec<Vec<f64>> = (0..PLACES)
                .map(|t| pointwise(&weights[tokens[t]].value, &weights[TOKENS + t].value, |e, p| e + p))
                .collect();
            let normal: Vec<(Vec<f64>, f64)> = start.iter().map(|x| normalized(machine, x, count)).collect();
            let product =
                |m: usize, machine: &mut Machine| -> Vec<Vec<f64>> { normal.iter().map(|n| matrices[m].times(machine, &n.0)).collect() };
            let (queries, keys, values) = (product(0, machine), product(1, machine), product(2, machine));
            let scale = 1.0 / count.sqrt();
            let mut shares = vec![vec![0.0; PLACES]; PLACES];
            let mut mixed = Vec::new();
            let mut middle = Vec::new();
            for t in 0..PLACES {
                let logits: Vec<f64> = (0..=t).map(|s| (scale * machine.sum(QUERY, &queries[t], &keys[s])).exp()).collect();
                let total: f64 = logits.iter().sum();
                (0..=t).for_each(|s| shares[t][s] = logits[s] / total);
                let mut mix = vec![0.0; values[0].len()];
                (0..=t).for_each(|s| add(&mut mix, shares[t][s], &values[s]));
                let mut stream = matrices[3].times(machine, &mix);
                add(&mut stream, 1.0, &start[t]);
                mixed.push(mix);
                middle.push(stream);
            }
            let mut above: Vec<Vec<f64>> = Vec::new();
            for t in 0..PLACES {
                let (argument, size) = normalized(machine, &middle[t], count);
                let mut input = matrices[4].times(machine, &argument);
                add(&mut input, 1.0, &weights[bias].value);
                let [active, slope] = Activation::Relu.apply(&[], &input);
                let mut last = matrices[5].times(machine, &active);
                add(&mut last, 1.0, &middle[t]);
                let (end, end_size) = normalized(machine, &last, count);
                let prediction = machine.sum(STREAM, &weights[read].value, &end);
                predictions.push(prediction);
                let label = task.labels[example] * (tokens[(t + 1) % PLACES] as f64 - 2.0);
                let error = (prediction - label) / (batch.len() * PLACES) as f64;
                add(&mut gradients[read], error, &end);
                let back: Vec<f64> = weights[read].value.iter().map(|w| error * w).collect();
                let mut back = normalized_back(machine, &back, &last, end_size, count);
                let hidden = matrices[5].transposed_times(machine, &back);
                let hidden = pointwise(&hidden, &slope, |b, d| b * d);
                add(&mut gradients[bias], 1.0, &hidden);
                let below = matrices[4].transposed_times(machine, &hidden);
                terms[5].push((back.clone(), active));
                terms[4].push((hidden, argument));
                add(&mut back, 1.0, &normalized_back(machine, &below, &middle[t], size, count));
                above.push(back);
            }
            let values_back: Vec<Vec<f64>> = above.iter().map(|b| matrices[3].transposed_times(machine, b)).collect();
            let mut backs = [&queries, &keys, &values].map(|v| vec![vec![0.0; v[0].len()]; PLACES]);
            for t in 0..PLACES {
                terms[3].push((above[t].clone(), mixed[t].clone()));
                let gains: Vec<f64> = (0..=t).map(|s| machine.sum(VALUE, &values_back[t], &values[s])).collect();
                let mean = dot(&gains, &shares[t]);
                for s in 0..=t {
                    let logit = scale * shares[t][s] * (gains[s] - mean);
                    add(&mut backs[0][t], logit, &keys[s]);
                    add(&mut backs[1][s], logit, &queries[t]);
                    add(&mut backs[2][s], shares[t][s], &values_back[t]);
                }
            }
            for t in 0..PLACES {
                let mut below = vec![0.0; start[t].len()];
                for (m, back) in backs.iter().enumerate() {
                    add(&mut below, 1.0, &matrices[m].transposed_times(machine, &back[t]));
                    terms[m].push((back[t].clone(), normal[t].0.clone()));
                }
                let mut back = normalized_back(machine, &below, &start[t], normal[t].1, count);
                add(&mut back, 1.0, &above[t]);
                add(&mut gradients[tokens[t]], 1.0, &back);
                add(&mut gradients[TOKENS + t], 1.0, &back);
            }
        }
        for (i, (weight, gradient)) in weights.iter_mut().zip(&gradients).enumerate() {
            let factor = if i == read { 1.0 / task.width } else { task.width };
            weight.step(task.rule.times(factor), gradient);
        }
        matrices.iter_mut().zip(terms).for_each(|(m, t)| m.step(task.rule, t));
    }
    Run {
        predictions,
        vectors: weights.into_iter().map(|w| w.value).collect(),
        matrices,
    }
}

fn transformer_start(widths: &[usize], seed: u64) -> Start {
    let mut rng = Rng::new(seed);
    let mut normal = |count: usize, size: f64| -> Vec<f64> { (0..count).map(|_| size * rng.normal()).collect() };
    let mut vectors: Vec<(usize, Vec<f64>)> = (0..TOKENS + PLACES).map(|_| (STREAM, normal(widths[STREAM], 1.0))).collect();
    vectors.push((STREAM, normal(widths[STREAM], 1.0 / widths[STREAM] as f64)));
    vectors.push((HIDDEN, normal(widths[HIDDEN], 0.3)));
    let places = [
        (QUERY, STREAM),
        (QUERY, STREAM),
        (VALUE, STREAM),
        (STREAM, VALUE),
        (HIDDEN, STREAM),
        (STREAM, HIDDEN),
    ];
    let matrices = places
        .iter()
        .map(|&(to, from)| {
            let data = normal(widths[to] * widths[from], 1.0 / (widths[from] as f64).sqrt());
            (to, from, Matrix { rows: widths[to], data })
        })
        .collect();
    Start::wide(widths, matrices, vectors)
}

pub(crate) fn difference(a: &[f64], b: &[f64]) -> f64 {
    largest(a.iter().zip(b).map(|(a, b)| a - b))
}

/// Trains the wide network, takes its narrow twin as an ordinary network and trains that by itself. `random` makes a
/// random start of given widths.
fn compare(
    name: &str,
    start: &Start,
    random: &dyn Fn(&[usize]) -> Start,
    task: &Task,
    train: fn(&mut Machine, &Task) -> Run,
) -> Vec<Finding> {
    let mut machine = Machine::new(start);
    let wide = train(&mut machine, task);
    let (twin, bound) = machine.twin();
    let widths = twin.widths();
    let narrow = train(&mut Machine::new(&twin.ordinary()), task);
    // The weights at the end and the signals of the units that were kept, times the roots of the weights of the units.
    let kept = |kind: usize, vector: &[f64], own: &[f64]| {
        let old = twin.units[kind].iter().zip(&twin.weights[kind]).map(|(&j, w)| vector[j] * w.sqrt());
        largest(old.zip(own).map(|(a, b)| a - b))
    };
    let vectors = twin.vectors.iter().zip(wide.vectors.iter().zip(&narrow.vectors));
    let end = largest(vectors.map(|((kind, _), (a, b))| kept(*kind, a, b)));
    let terms = wide.matrices.iter().zip(&narrow.matrices).flat_map(|(a, b)| {
        let pairs = a.terms.iter().zip(&b.terms);
        pairs.flat_map(|(old, new)| [kept(a.to, &old.0, &new.0), kept(a.from, &old.1, &new.1)])
    });
    let end = end.max(largest(terms));
    let still = Rule {
        rate: 0.0,
        momentum: 0.0,
        decay: 0.0,
    };
    let still = train(
        &mut Machine::new(start),
        &Task {
            rule: still,
            ..task.clone()
        },
    );
    let own = Task {
        width: widths[0] as f64,
        ..task.clone()
    };
    let random = train(&mut Machine::new(&random(&widths)), &own);
    let finding = |what: &str, value: f64, expected: Expected| Finding {
        name: format!("{name}: {what}"),
        value,
        expected,
    };
    vec![
        finding(
            "units of the narrow twin in all",
            widths.iter().sum::<usize>() as f64,
            Expected::AtMost(bound as f64),
        ),
        finding(
            "largest change of a prediction of the wide network by the training",
            difference(&wide.predictions, &still.predictions),
            Expected::AtLeast(0.2),
        ),
        finding(
            "largest difference between the predictions of the wide network and its twin",
            difference(&wide.predictions, &narrow.predictions),
            Expected::AtMost(1e-12),
        ),
        finding(
            "largest difference between the weights at the end and the signals of the twin and those of the units it keeps",
            end,
            Expected::AtMost(1e-10),
        ),
        finding(
            "largest difference between the predictions of the wide network and a random one of the size of the twin",
            difference(&wide.predictions, &random.predictions),
            Expected::AtLeast(0.03),
        ),
    ]
}

fn run() -> Vec<Finding> {
    let deep = |width: usize| {
        let start = perceptron_start(&[width, width], 4, 7);
        let name = format!("two hidden layers of {width} units");
        compare(&name, &start, &|w| perceptron_start(w, 4, 8), &deep_task(width), perceptron)
    };
    let other = || {
        let start = recurrent_start(1000, 3, 9);
        let name = "recurrent network with 1000 units";
        let task = recurrent_task(1000);
        let mut findings = compare(name, &start, &|w| recurrent_start(w[0], 3, 10), &task, recurrent);
        let start = transformer_start(&[600, 300, 300, 600], 11);
        let name = "transformer with 1800 units";
        findings.extend(compare(
            name,
            &start,
            &|w| transformer_start(w, 12),
            &transformer_task(600),
            transformer,
        ));
        findings
    };
    // The networks take the longest one after the other, so each has a thread.
    thread::scope(|scope| {
        let mut runs: Vec<_> = [500, 1000, 2000].iter().map(|&width| scope.spawn(move || deep(width))).collect();
        runs.push(scope.spawn(other));
        runs.into_iter().flat_map(|run| run.join().unwrap_or_default()).collect()
    })
}

pub(crate) const RULE: Rule = Rule {
    rate: 0.3,
    momentum: 0.5,
    decay: 0.001,
};

pub(crate) fn batches(steps: usize, size: usize, examples: usize) -> Vec<Vec<usize>> {
    (0..steps).map(|k| (0..size).map(|i| (k * size + i) % examples).collect()).collect()
}

pub(crate) fn random_inputs(count: usize, size: usize, seed: u64) -> Vec<Vec<f64>> {
    let mut rng = Rng::new(seed);
    (0..count).map(|_| (0..size).map(|_| rng.normal()).collect()).collect()
}

pub(crate) fn deep_task(width: usize) -> Task {
    Task {
        width: width as f64,
        inputs: random_inputs(4, 4, 1),
        labels: vec![1.0, -1.0, 0.5, -0.5],
        batches: batches(6, 2, 4),
        fresh: random_inputs(5, 4, 2),
        rule: RULE,
        activation: Activation::Relu,
    }
}

fn recurrent_task(width: usize) -> Task {
    Task {
        inputs: random_inputs(4, 3 * TIMES, 3),
        batches: batches(4, 2, 4),
        fresh: Vec::new(),
        activation: Activation::Tanh,
        ..deep_task(width)
    }
}

fn transformer_task(width: usize) -> Task {
    Task {
        inputs: vec![vec![0.0, 1.0], vec![3.0, 4.0], vec![1.0, 3.0]],
        labels: vec![1.0, -1.0, 0.5],
        batches: batches(4, 1, 3),
        fresh: Vec::new(),
        ..deep_task(width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gradient that one step uses, against differences of the loss.
    fn check_gradient(start: &Start, task: &Task, train: fn(&mut Machine, &Task) -> Run, loss: &dyn Fn(&[f64]) -> f64) {
        let rule = Rule {
            rate: 1.0,
            momentum: 0.0,
            decay: 0.0,
        };
        let one = Task {
            width: 1.0,
            batches: vec![task.batches[0].clone()],
            fresh: Vec::new(),
            rule,
            ..task.clone()
        };
        let value = |start: &Start| loss(&train(&mut Machine::new(start), &one).predictions);
        // With a fresh input the backward pass of the last step is needed.
        let run = train(
            &mut Machine::new(start),
            &Task {
                fresh: one.inputs[..1].to_vec(),
                ..one.clone()
            },
        );
        let mut rng = Rng::new(5);
        for (v, after) in run.vectors.iter().enumerate() {
            let direction: Vec<f64> = after.iter().map(|_| rng.normal()).collect();
            let moved = |by: f64| {
                let mut start = start.clone();
                add(&mut start.vectors[v].1, by, &direction);
                value(&start)
            };
            let slope = (moved(1e-5) - moved(-1e-5)) / 2e-5;
            let gradient = dot(&direction, &start.vectors[v].1) - dot(&direction, after);
            assert!((slope - gradient).abs() < 1e-6, "vector {v}: {slope} {gradient}");
        }
        for (m, trained) in run.matrices.iter().enumerate() {
            let (to, from) = (start.widths()[trained.to], start.widths()[trained.from]);
            let column: Vec<f64> = (0..to).map(|_| rng.normal()).collect();
            let row: Vec<f64> = (0..from).map(|_| rng.normal()).collect();
            let moved = |by: f64| {
                let mut start = start.clone();
                for (j, r) in row.iter().enumerate() {
                    add(start.matrices[m].2.column_mut(j), by * r, &column);
                }
                value(&start)
            };
            let slope = (moved(1e-5) - moved(-1e-5)) / 2e-5;
            let gradient: f64 = trained.terms.iter().map(|t| -t.2[0] * dot(&t.0, &column) * dot(&t.1, &row)).sum();
            assert!((slope - gradient).abs() < 1e-6, "matrix {m}: {slope} {gradient}");
        }
    }

    fn squared(predictions: &[f64], labels: &[f64]) -> f64 {
        let squares: f64 = predictions.iter().zip(labels).map(|(p, y)| (p - y).powi(2)).sum();
        squares / (2 * labels.len()) as f64
    }

    #[test]
    fn gradients_are_those_of_the_loss() {
        let task = deep_task(1);
        let labels = [task.labels[0], task.labels[1]];
        check_gradient(&perceptron_start(&[7, 6, 5], 4, 3), &task, perceptron, &|p| {
            squared(&p[..2], &labels)
        });
        let task = recurrent_task(1);
        check_gradient(&recurrent_start(8, 3, 3), &task, recurrent, &|p| squared(p, &labels));
        let task = Task {
            batches: vec![vec![0, 1]],
            ..transformer_task(1)
        };
        let labels: Vec<f64> = (0..2)
            .flat_map(|e| (0..PLACES).map(move |t| (e, t)))
            .map(|(e, t)| task.labels[e] * (task.inputs[e][(t + 1) % PLACES] - 2.0))
            .collect();
        check_gradient(&transformer_start(&[7, 5, 6, 8], 3), &task, transformer, &|p| squared(p, &labels));
    }

    #[test]
    fn few_units_keep_the_sums() {
        let mut rng = Rng::new(3);
        let values = Matrix {
            rows: 200,
            data: (0..200 * 9).map(|_| rng.normal()).collect(),
        };
        let kept = few_units(&values, &[1.0; 200], &[4, 5]);
        assert!(kept.len() <= 11 && kept.iter().all(|k| k.1 > 0.0));
        for r in 0..9 {
            let new: f64 = kept.iter().map(|k| k.1 * values.at(k.0, r)).sum();
            assert!((new - values.column(r).iter().sum::<f64>()).abs() < 1e-10);
        }
    }
}
