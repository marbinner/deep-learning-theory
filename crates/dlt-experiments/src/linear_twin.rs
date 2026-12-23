//! ReLU networks whose training run is repeated by a random part of their units, with a number of units in proportion to
//! the number of examples.

use std::thread;

use dlt_figures::rng::Rng;

use crate::narrow_twin::{Factored, Matrix, RULE, Rule, add, batches, dot, largest, new_matrix, random_inputs};
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "linear-twin-of-a-relu-network",
    title: "ReLU networks and twins with few units for each example",
    method: "Networks with two hidden layers of 2000 units or three of 1000, the ReLU, 128 inputs, biases and one output are \
             trained by SGD on 12, 24, 48 or 96 examples, with three hidden layers on 24. The entries of the inputs are \
             independent standard normal numbers. Each label is 1 or -1 with equal probability. At the start all weights are \
             independent normal numbers with mean zero. Their variance is one divided by the number of inputs for the weights \
             from the input, two divided by the width for the matrices between hidden layers, and one divided by the square \
             of the width for the weights to the output. The biases of the hidden units have the standard deviation 0.3, and \
             the bias of the output is zero. The loss of a step is half of the mean squared error on its 2 examples. No \
             example is used twice. The buffer of the momentum is 0.5 times the old one plus the gradient. In each step all \
             weights and biases are multiplied by 0.999, and then the learning rate times the buffer is taken away. The \
             learning rate is 0.05 for the matrices between hidden layers and the bias of the output, 0.05 times the width \
             for the weights from the input and the biases of the hidden units, and 0.05 divided by the width for the weights \
             to the output. At the end the network is applied to 5 other inputs. The program draws 5 random units in each \
             hidden layer for each pass through the network. It looks for squares of the factors near equal ones that satisfy \
             the linear equations of the first part of the theorem, and sets squares that would fall below a fifth of the \
             equal one to this value. Then it computes the smallest free entries of the silent units that solve the other \
             equations and the new matrices from the formula of the proof. The twin is an ordinary ReLU network. It is \
             trained by the same function as the wide network, with the learning rates of the wide one, and all predictions \
             are compared. A draw of units is replaced by a new one if no such squares are found. For all pairs of passes the \
             program also counts the units that are silent in the first and not in the second. In two runs with two hidden \
             layers of 1000 units 12 or 6 examples with 6 inputs are used 4 times each, always in the same order. The \
             learning rate is 0.1 with 12 and 0.02 with 6 examples in place of 0.05. With 6 examples the equations are kept \
             for all pairs of passes with the same example, with 400 units in each layer. For the leaky ReLU with the slope \
             0.1 and two hidden layers of 2000 units there are no free entries. With 24 examples the network gets 5 units for \
             each pass and the equations of each pass with itself. With 8 examples it gets 400 units in each layer and the \
             equations for all pairs of passes.",
    file: file!(),
    run,
};

const BATCH: usize = 2;
const FRESH: usize = 5;
const RATE: f64 = 0.05;
/// The number of units in each hidden layer of the twin for each pass.
const UNITS: usize = 5;

/// A fully connected network with one output. A matrix leads from each layer to the next.
#[derive(Clone)]
struct Network {
    matrices: Vec<Matrix>,
    biases: Vec<Vec<f64>>,
}

/// What a network is trained on. The slope is that of the activation for negative inputs.
struct Task {
    /// The number of units by which the learning rates of the parts differ.
    width: f64,
    inputs: Vec<Vec<f64>>,
    labels: Vec<f64>,
    batches: Vec<Vec<usize>>,
    fresh: Vec<Vec<f64>>,
    rule: Rule,
    slope: f64,
}

/// One pass through the network. The lists have an entry for each layer after the input, the last one is the output.
struct Pass {
    step: usize,
    /// The arguments of the matrices, their products without the biases, and the slopes of the activation.
    arguments: Vec<Vec<f64>>,
    products: Vec<Vec<f64>>,
    slopes: Vec<Vec<f64>>,
    /// The derivatives of the loss in the inputs of the units, and the products of the transposed matrices with them.
    backs: Vec<Vec<f64>>,
    below: Vec<Vec<f64>>,
    /// The part of each unit of the last hidden layer in the prediction.
    shares: Vec<f64>,
    prediction: f64,
}

fn times(matrix: &Matrix, argument: &[f64]) -> Vec<f64> {
    let mut result = vec![0.0; matrix.rows];
    argument
        .iter()
        .enumerate()
        .for_each(|(j, x)| add(&mut result, *x, matrix.column(j)));
    result
}

fn transposed_times(matrix: &Matrix, argument: &[f64]) -> Vec<f64> {
    (0..matrix.columns()).map(|j| dot(matrix.column(j), argument)).collect()
}

fn forward(network: &Network, input: &[f64], step: usize, slope: f64) -> Pass {
    let layers = network.matrices.len();
    let (mut arguments, mut products, mut slopes) = (vec![input.to_vec()], Vec::new(), Vec::new());
    for (l, (matrix, bias)) in network.matrices.iter().zip(&network.biases).enumerate() {
        let product = times(matrix, &arguments[l]);
        let own: Vec<f64> = product.iter().zip(bias).map(|(p, b)| p + b).collect();
        let slope_of = |h: &f64| if l + 1 == layers || *h > 0.0 { 1.0 } else { slope };
        slopes.push(own.iter().map(slope_of).collect::<Vec<f64>>());
        arguments.push(own.iter().map(|h| h * slope_of(h)).collect());
        products.push(product);
    }
    let last = &network.matrices[layers - 1];
    let shares = arguments[layers - 1].iter().enumerate().map(|(j, g)| g * last.at(0, j)).collect();
    let prediction = arguments[layers][0];
    Pass {
        step,
        arguments,
        products,
        slopes,
        backs: Vec::new(),
        below: Vec::new(),
        shares,
        prediction,
    }
}

/// Trains the network by the rule and gives all passes in their order and the network at the end.
fn train(start: &Network, task: &Task) -> (Vec<Pass>, Network) {
    let mut network = start.clone();
    let layers = network.matrices.len();
    let mut buffers = network.clone();
    buffers.matrices.iter_mut().for_each(|m| m.data.fill(0.0));
    buffers.biases.iter_mut().for_each(|b| b.fill(0.0));
    let mut passes: Vec<Pass> = Vec::new();
    for (step, batch) in task.batches.iter().enumerate() {
        buffers
            .matrices
            .iter_mut()
            .for_each(|m| m.data.iter_mut().for_each(|x| *x *= task.rule.momentum));
        buffers
            .biases
            .iter_mut()
            .for_each(|b| b.iter_mut().for_each(|x| *x *= task.rule.momentum));
        for &example in batch {
            let mut pass = forward(&network, &task.inputs[example], step, task.slope);
            let mut back = vec![(pass.prediction - task.labels[example]) / batch.len() as f64];
            for l in (0..layers).rev() {
                for (j, g) in pass.arguments[l].iter().enumerate() {
                    add(buffers.matrices[l].column_mut(j), *g, &back);
                }
                add(&mut buffers.biases[l], 1.0, &back);
                let below = transposed_times(&network.matrices[l], &back);
                pass.backs.insert(0, back);
                back = if l > 0 {
                    below.iter().zip(&pass.slopes[l - 1]).map(|(b, s)| b * s).collect()
                } else {
                    Vec::new()
                };
                pass.below.insert(0, below);
            }
            passes.push(pass);
        }
        for l in 0..layers {
            let factor = |of_bias: bool| match l {
                0 => task.width,
                _ if l + 1 < layers => {
                    if of_bias {
                        task.width
                    } else {
                        1.0
                    }
                }
                _ => {
                    if of_bias {
                        1.0
                    } else {
                        1.0 / task.width
                    }
                }
            };
            let keep = 1.0 - task.rule.decay;
            let matrix = network.matrices[l].data.iter_mut().zip(&buffers.matrices[l].data);
            matrix.for_each(|(w, b)| *w = keep * *w - factor(false) * task.rule.rate * b);
            let bias = network.biases[l].iter_mut().zip(&buffers.biases[l]);
            bias.for_each(|(w, b)| *w = keep * *w - factor(true) * task.rule.rate * b);
        }
    }
    for input in &task.fresh {
        passes.push(forward(&network, input, task.batches.len(), task.slope));
    }
    (passes, network)
}

/// The matrix between hidden layers that a step meets is the first one times the first number, minus the products of
/// the derivatives and the activations of earlier passes times the numbers of the second list.
fn history(steps: &[usize], count: usize, rule: Rule) -> Vec<(f64, Vec<f64>)> {
    let (mut first, mut current, mut buffer) = (1.0, vec![0.0; steps.len()], vec![0.0; steps.len()]);
    (0..=count)
        .map(|step| {
            let now = (first, current.clone());
            first *= 1.0 - rule.decay;
            for (t, own) in steps.iter().enumerate() {
                buffer[t] = rule.momentum * buffer[t] + if *own == step { 1.0 } else { 0.0 };
                current[t] = (1.0 - rule.decay) * current[t] + rule.rate * buffer[t];
            }
            now
        })
        .collect()
}

/// Weights near equal ones that satisfy the equations with the given coefficients and sums, with
/// none below a fifth of the equal one, or nothing if they are not found.
fn near_equal(mut rows: Vec<(Vec<f64>, f64)>, equal: f64) -> Option<Vec<f64>> {
    let count = rows[0].0.len();
    for (row, sum) in &mut rows {
        let size = dot(row, row).sqrt().max(f64::MIN_POSITIVE);
        row.iter_mut().for_each(|x| *x /= size);
        *sum /= size;
    }
    let missing = |weights: &[f64]| -> Vec<f64> { rows.iter().map(|(row, sum)| sum - dot(row, weights)).collect() };
    let mut weights = vec![equal; count];
    let mut free = vec![true; count];
    for _ in 0..50 {
        let part = Matrix::from_fn(count, rows.len(), |j, r| if free[j] { rows[r].0[j] } else { 0.0 });
        let factored = Factored::new(part, 1e-12);
        for _ in 0..3 {
            let change = factored.with_products(&missing(&weights));
            add(&mut weights, 1.0, &change);
        }
        if largest(missing(&weights).into_iter()) > 1e-9 {
            return None;
        }
        let low: Vec<usize> = (0..count).filter(|&j| free[j] && weights[j] < 0.2 * equal).collect();
        if low.is_empty() {
            return Some(weights);
        }
        for j in low {
            weights[j] = 0.2 * equal;
            free[j] = false;
        }
    }
    None
}

/// The wide run and what the construction of a twin needs from it.
struct Made<'a> {
    passes: &'a [Pass],
    /// The number of passes whose derivatives are used, which are the first ones.
    trained: usize,
    history: Vec<(f64, Vec<f64>)>,
    /// Pairs of passes for which an equation is kept. The second pass can be any one.
    pairs: Vec<Vec<usize>>,
}

impl Made<'_> {
    /// The equations with (9) of the matrix that leads from hidden layer `l` to the next one, as linear equations for the
    /// weights of the units in one of the two layers. The other layer has the given units and weights. The sum of an
    /// equation is its value with all units of the wide layer.
    fn equations(&self, l: usize, for_upper: bool, drawn: &[usize], others: &[(usize, f64)]) -> Vec<(Vec<f64>, f64)> {
        let layer = |upper: bool, t: usize| {
            if upper {
                &self.passes[t].backs[l + 1]
            } else {
                &self.passes[t].arguments[l + 1]
            }
        };
        let mut rows = Vec::new();
        for (r, partners) in self.pairs.iter().enumerate() {
            for &s in partners {
                let (first_r, factors_r) = &self.history[self.passes[r].step];
                let (first_s, factors_s) = &self.history[self.passes[s].step];
                // The sum over the other layer for each earlier pass, and the factor of the list of that pass.
                let last = if for_upper { s } else { r };
                let known = layer(!for_upper, last);
                let mut list = vec![0.0; layer(for_upper, 0).len()];
                for t in 0..self.trained {
                    let factor = first_r * factors_s[t] - first_s * factors_r[t];
                    if factor != 0.0 {
                        let sum: f64 = others.iter().map(|&(j, w)| w * layer(!for_upper, t)[j] * known[j]).sum();
                        add(&mut list, factor * sum, layer(for_upper, t));
                    }
                }
                if for_upper {
                    add(&mut list, *first_r, &self.passes[s].products[l + 1]);
                } else {
                    add(&mut list, -first_s, &self.passes[r].below[l + 1]);
                }
                let own = layer(for_upper, if for_upper { r } else { s });
                let value: Vec<f64> = list.iter().zip(own).map(|(a, b)| a * b).collect();
                rows.push((drawn.iter().map(|&j| value[j]).collect(), value.iter().sum()));
            }
        }
        rows
    }

    /// Weights for the drawn units of all hidden layers that solve the equations (8) and those with (9) of the proof.
    fn weights(&self, drawn: &[Vec<usize>]) -> Option<Vec<Vec<f64>>> {
        let hidden = drawn.len();
        let mut weights: Vec<Vec<f64>> = vec![Vec::new(); hidden];
        for l in (0..hidden).rev() {
            let mut rows = Vec::new();
            if l + 1 == hidden {
                for pass in self.passes {
                    rows.push((drawn[l].iter().map(|&j| pass.shares[j]).collect(), pass.shares.iter().sum()));
                }
            } else {
                let above: Vec<(usize, f64)> = drawn[l + 1].iter().copied().zip(weights[l + 1].iter().copied()).collect();
                rows.extend(self.equations(l, false, &drawn[l], &above));
            }
            if l > 0 {
                let all: Vec<(usize, f64)> = (0..self.passes[0].products[l - 1].len()).map(|j| (j, 1.0)).collect();
                rows.extend(self.equations(l - 1, true, &drawn[l], &all));
            }
            weights[l] = near_equal(rows, self.passes[0].products[l].len() as f64 / drawn[l].len() as f64)?;
        }
        Some(weights)
    }

    /// The twin on the drawn units, as an ordinary network, or nothing if the conditions of the theorem fail.
    fn twin(&self, start: &Network, drawn: &[Vec<usize>], slope: f64) -> Option<Network> {
        let (hidden, passes, trained) = (drawn.len(), self.passes, self.trained);
        let weights = self.weights(drawn)?.into_iter();
        let roots: Vec<Vec<f64>> = weights.map(|w| w.into_iter().map(f64::sqrt).collect()).collect();
        let kept = |l: usize, vector: &[f64]| -> Vec<f64> { drawn[l].iter().zip(&roots[l]).map(|(&j, r)| r * vector[j]).collect() };
        let mut matrices = vec![Matrix::from_fn(drawn[0].len(), start.matrices[0].columns(), |at, i| {
            roots[0][at] * start.matrices[0].at(drawn[0][at], i)
        })];
        for l in 0..hidden - 1 {
            let g: Vec<Vec<f64>> = passes.iter().map(|p| kept(l, &p.arguments[l + 1])).collect();
            let u: Vec<Vec<f64>> = passes[..trained].iter().map(|p| kept(l + 1, &p.backs[l + 1])).collect();
            // The lists F and V of (6).
            let list = |pass: &Pass, mut list: Vec<f64>, own: &[f64], same: &[Vec<f64>], other: &[Vec<f64>]| {
                let (first, factors) = &self.history[pass.step];
                (0..trained).for_each(|t| add(&mut list, factors[t] * dot(&same[t], own), &other[t]));
                list.iter_mut().for_each(|x| *x /= first);
                list
            };
            let ahead: Vec<Vec<f64>> = passes
                .iter()
                .zip(&g)
                .map(|(pass, own)| list(pass, kept(l + 1, &pass.products[l + 1]), own, &g, &u))
                .collect();
            let mut behind: Vec<Vec<f64>> = passes[..trained]
                .iter()
                .zip(&u)
                .map(|(pass, own)| list(pass, kept(l, &pass.below[l + 1]), own, &u, &g))
                .collect();
            for (r, list) in behind.iter_mut().enumerate() {
                if slope != 0.0 {
                    break;
                }
                // The entries of the silent units are free. They are changed such that all numbers (9) are zero.
                let silent: Vec<usize> = (0..list.len()).filter(|&at| passes[r].slopes[l][drawn[l][at]] == 0.0).collect();
                let of = |some: &[usize]| Factored::new(Matrix::from_fn(silent.len(), some.len(), |at, s| g[some[s]][silent[at]]), 1e-9);
                let all: Vec<usize> = (0..passes.len()).collect();
                let factored = of(&all);
                if factored.rank() < passes.len() - self.pairs[r].len() + of(&self.pairs[r]).rank() {
                    return None;
                }
                let wanted: Vec<f64> = all.iter().map(|&s| dot(&u[r], &ahead[s]) - dot(list, &g[s])).collect();
                let change = factored.with_products(&wanted);
                silent.iter().zip(change).for_each(|(&at, x)| list[at] += x);
            }
            let units = |count: usize| -> Vec<(usize, f64)> { (0..count).map(|j| (j, 1.0)).collect() };
            let pairs = |a: Vec<Vec<f64>>, b: Vec<Vec<f64>>| -> Vec<[Vec<f64>; 2]> { a.into_iter().zip(b).map(|(a, b)| [a, b]).collect() };
            matrices.push(new_matrix(
                &units(drawn[l + 1].len()),
                &units(drawn[l].len()),
                &pairs(g, ahead),
                &pairs(u, behind),
            ));
        }
        let last = &start.matrices[hidden];
        matrices.push(Matrix::from_fn(1, drawn[hidden - 1].len(), |_, at| {
            roots[hidden - 1][at] * last.at(0, drawn[hidden - 1][at])
        }));
        let mut biases: Vec<Vec<f64>> = (0..hidden).map(|l| kept(l, &start.biases[l])).collect();
        biases.push(start.biases[hidden].clone());
        Some(Network { matrices, biases })
    }
}

fn random_network(inputs: usize, widths: &[usize], rng: &mut Rng) -> Network {
    let mut matrix = |to: usize, from: usize, size: f64| Matrix {
        rows: to,
        data: (0..to * from).map(|_| size * rng.normal()).collect(),
    };
    let mut matrices = vec![matrix(widths[0], inputs, 1.0 / (inputs as f64).sqrt())];
    for pair in widths.windows(2) {
        matrices.push(matrix(pair[1], pair[0], (2.0 / pair[0] as f64).sqrt()));
    }
    let last = widths[widths.len() - 1];
    matrices.push(matrix(1, last, 1.0 / last as f64));
    let mut biases: Vec<Vec<f64>> = widths.iter().map(|&w| (0..w).map(|_| 0.3 * rng.normal()).collect()).collect();
    biases.push(vec![0.0]);
    Network { matrices, biases }
}

/// The largest singular value.
fn norm(matrix: &Matrix) -> f64 {
    let mut vector = vec![1.0; matrix.columns()];
    let mut size = 0.0;
    for _ in 0..200 {
        vector = transposed_times(matrix, &times(matrix, &vector));
        size = dot(&vector, &vector).sqrt();
        vector.iter_mut().for_each(|v| *v /= size);
    }
    size.sqrt()
}

fn draw(from: usize, count: usize, rng: &mut Rng) -> Vec<usize> {
    let mut all: Vec<usize> = (0..from).collect();
    for i in 0..count {
        let j = i + (rng.uniform() * (from - i) as f64) as usize;
        all.swap(i, j.min(from - 1));
    }
    all.truncate(count);
    all
}

fn difference(a: &[Pass], b: &[Pass]) -> f64 {
    largest(a.iter().zip(b).map(|(a, b)| a.prediction - b.prediction))
}

fn task(width: usize, count: usize, inputs: usize, examples: usize, slope: f64, rate: f64) -> Task {
    let mut rng = Rng::new(3);
    Task {
        width: width as f64,
        inputs: random_inputs(examples, inputs, 1),
        labels: (0..examples).map(|_| if rng.uniform() < 0.5 { 1.0 } else { -1.0 }).collect(),
        batches: batches(count / BATCH, BATCH, examples),
        fresh: random_inputs(FRESH, inputs, 2),
        rule: Rule { rate, ..RULE },
        slope,
    }
}

fn finding(name: &str, what: &str, value: f64, expected: Expected) -> Finding {
    Finding {
        name: format!("{name}: {what}"),
        value,
        expected,
    }
}

/// The pairs of passes for which an equation is kept: each pass with itself, those with the same example, or all.
#[derive(Clone, Copy, PartialEq)]
enum Kept {
    Itself,
    Same,
    All,
}

/// A wide network, the passes that train it, and the number of units that its twin gets in each hidden layer.
struct Case<'a> {
    name: &'a str,
    widths: &'a [usize],
    /// The number of processed examples and of different ones.
    count: usize,
    examples: usize,
    inputs: usize,
    slope: f64,
    rate: f64,
    units: usize,
    kept: Kept,
}

/// Trains a wide network, makes its twin and trains that by itself.
fn compare(case: &Case) -> Vec<Finding> {
    let &Case {
        name,
        widths,
        count,
        slope,
        ..
    } = case;
    let mut task = task(widths[0], count, case.inputs, case.examples, slope, case.rate);
    let mut rng = Rng::new(7);
    let wide = random_network(case.inputs, widths, &mut rng);
    let (passes, _) = train(&wide, &task);
    let steps: Vec<usize> = passes[..count].iter().map(|p| p.step).collect();
    let same = |r: usize, s: usize| s < count && s % case.examples == r % case.examples;
    let partners = |r: usize| {
        (0..passes.len())
            .filter(|&s| s == r || case.kept == Kept::All || case.kept == Kept::Same && same(r, s))
            .collect()
    };
    let made = Made {
        passes: &passes,
        trained: count,
        history: history(&steps, task.batches.len(), task.rule),
        pairs: (0..count).map(partners).collect(),
    };
    let mut tries = 0.0;
    let twin = (0..20).find_map(|_| {
        tries += 1.0;
        let drawn: Vec<Vec<usize>> = widths.iter().map(|&w| draw(w, case.units, &mut rng)).collect();
        made.twin(&wide, &drawn, slope)
    });
    let Some(narrow) = twin else {
        return vec![finding(name, "twins found", 0.0, Expected::AtLeast(1.0))];
    };
    let (own, _) = train(&narrow, &task);
    task.rule = Rule {
        rate: 0.0,
        momentum: 0.0,
        decay: 0.0,
        ..RULE
    };
    let (before, _) = train(&wide, &task);
    let units = (widths.len() * case.units) as f64;
    let mut findings = vec![finding(
        name,
        "units of the twin in all",
        units,
        Expected::Near { value: units, within: 0.0 },
    )];
    if slope != 0.0 && case.kept != Kept::All {
        findings.push(finding(
            name,
            "largest difference between the predictions of the wide network and the network made in the same way",
            difference(&passes, &own),
            Expected::AtLeast(0.01),
        ));
        return findings;
    }
    findings.push(finding(
        name,
        "random draws of units until a twin was found",
        tries,
        Expected::AtMost(20.0),
    ));
    findings.push(finding(
        name,
        "largest change of a prediction of the wide network by the training",
        difference(&passes, &before),
        Expected::AtLeast(0.1),
    ));
    findings.push(finding(
        name,
        "largest difference between the predictions of the wide network and the twin",
        difference(&passes, &own),
        Expected::AtMost(1e-8),
    ));
    findings.push(finding(
        name,
        "largest singular value of the first new matrix, divided by that of the wide network",
        norm(&narrow.matrices[1]) / norm(&wide.matrices[1]),
        Expected::AtMost(50.0),
    ));
    if slope == 0.0 && case.examples == count {
        // The number (4) of the theorem, and the bound (3) that it gives.
        let all = passes.len() as f64;
        let least = least_share(&passes, count, widths);
        let share = least - all / widths[0] as f64;
        let bound = (widths.len() - 1) as f64 * (2.0 * count as f64 + (2.0 * all / share).ceil()) + all;
        let what = "least share of the units of a layer before the last that are silent in one pass and not in another";
        findings.push(finding(name, what, least, Expected::AtLeast(0.08)));
        findings.push(finding(name, "the bound (3) with the number (4)", bound, Expected::AtMost(5000.0)));
    }
    findings
}

/// The least share of units that are silent in a pass that trains and not in another one, over all such pairs and all
/// hidden layers but the last.
fn least_share(passes: &[Pass], trained: usize, widths: &[usize]) -> f64 {
    let mut least = f64::INFINITY;
    for (l, width) in widths.iter().enumerate().take(widths.len() - 1) {
        for r in 0..trained {
            for s in (0..passes.len()).filter(|&s| s != r) {
                let pairs = passes[r].slopes[l].iter().zip(&passes[s].slopes[l]);
                let count = pairs.filter(|(r, s)| **r == 0.0 && **s > 0.0).count();
                least = least.min(count as f64 / *width as f64);
            }
        }
    }
    least
}

fn run() -> Vec<Finding> {
    let usual = Case {
        name: "",
        widths: &[2000, 2000],
        count: 0,
        examples: 0,
        inputs: 128,
        slope: 0.0,
        rate: RATE,
        units: 0,
        kept: Kept::Itself,
    };
    let once = |name: &'static str, count: usize| Case {
        name,
        count,
        examples: count,
        units: UNITS * (count + FRESH),
        ..usual
    };
    let cases = [
        once("12 examples", 12),
        once("24 examples", 24),
        once("48 examples", 48),
        once("96 examples", 96),
        Case {
            widths: &[1000, 1000, 1000],
            ..once("three hidden layers, 24 examples", 24)
        },
        Case {
            widths: &[1000, 1000],
            examples: 12,
            inputs: 6,
            rate: 0.1,
            ..once("12 examples with 6 inputs, each used 4 times", 48)
        },
        Case {
            widths: &[1000, 1000],
            examples: 6,
            inputs: 6,
            rate: 0.02,
            units: 400,
            kept: Kept::Same,
            ..once("6 examples with 6 inputs, each used 4 times, small learning rate", 24)
        },
        Case {
            slope: 0.1,
            ..once("leaky ReLU, 24 examples", 24)
        },
        Case {
            slope: 0.1,
            units: 400,
            kept: Kept::All,
            ..once("leaky ReLU, 8 examples, all equations", 8)
        },
    ];
    let cases = &cases;
    thread::scope(|scope| {
        let mut runs: Vec<_> = (0..4)
            .map(|first| scope.spawn(move || cases.iter().skip(first).step_by(4).map(compare).collect::<Vec<_>>()))
            .collect();
        let mut findings: Vec<Vec<Vec<Finding>>> = runs.drain(..).map(|run| run.join().unwrap_or_default()).collect();
        // Back into the order of the cases.
        let mut ordered = Vec::new();
        for at in 0..cases.len() {
            if let Some(own) = findings[at % 4].get_mut(at / 4) {
                ordered.append(own);
            }
        }
        ordered
    })
}
