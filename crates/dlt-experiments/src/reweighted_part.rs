//! A few units of a wide two-layer network with new multipliers repeat its training run.

use dlt_figures::rng::Rng;

use crate::narrow_twin::{
    Factored, Machine, Matrix, RULE, Rule, Run, Start, Task, add, batches, deep_task, difference, dot, few_units, perceptron,
    perceptron_start, random_inputs,
};
use crate::predictive_numbers::eigen;
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "part-of-a-wide-two-layer-network",
    title: "A few units of a wide two-layer network with new multipliers",
    method: "A network with one hidden layer of 3000 units with the ReLU, 5 inputs, biases and one output is trained by SGD \
             with momentum 0.5 and weight decay for 10 steps with 2 new examples each on the squared loss. The learning rate \
             is 0.3 times the width for the weights from the input and the biases and 0.3 divided by the width for the \
             weights to the output, and all weights are multiplied by 0.999 in each step. The start is normal with the \
             standard deviations 1, 0.3 and one over the width for these three. The parts keep the learning rates of the wide \
             network. For each unit the program keeps its 20 contributions to the predictions of the run. Carathéodory's \
             elimination finds at most 20 units with positive multipliers and the same 20 sums. The elimination in the proof \
             of the second statement finds at most N + 40 units, where the functions of the units at the end are compared on \
             300 random inputs. It uses ε = 1 and groups of 42 free units, so the bound on the distance is twice that of the \
             theorem. Each part starts with the old weights times the roots of the multipliers and is trained by itself as an \
             ordinary network. Its predictions are compared with those of the wide network in all steps, and at the end on \
             1000 other random inputs by the root of the mean square. For comparison, 9 random parts of the same size get \
             equal multipliers, and the middle one of the 9 values is given. For random parts of 26 to 74 units the program \
             decides by the method of least squares with positive multipliers whether the 20 sums can be reached, 400 times \
             for each size. The last network has a stream u of dimension 4, u = Ex, one hidden layer with u + Σ a ReLU(w·u + \
             b) over 3000 units, and a linear output, and all weights are trained with the learning rate 0.05 and a weight \
             decay of 0.001 that is added to the gradient. There the program keeps the 160 contributions of each unit to the \
             sums that the rest of the network gets forward and backward.",
    file: file!(),
    run,
};

const WIDTH: usize = 3000;
const INPUTS: usize = 5;
const STEPS: usize = 10;
const BATCH: usize = 2;
/// The number of processed examples, which is the number of predictions of the run.
const COUNT: usize = STEPS * BATCH;
/// The inputs on which the functions of the units are compared, and other inputs for a test.
const SAMPLE: usize = 300;
const FRESH: usize = 1000;
/// The number of random parts of which the middle one is reported.
const DRAWS: usize = 9;
/// The number of random parts that are tested for one size.
const SHARES: usize = 400;

fn task() -> Task {
    let inputs = random_inputs(COUNT, INPUTS, 1);
    let labels = inputs.iter().map(|x| (x[0] * x[1]).signum() + 0.5 * x[2]).collect();
    Task {
        inputs,
        labels,
        batches: batches(STEPS, BATCH, COUNT),
        fresh: random_inputs(SAMPLE + FRESH, INPUTS, 2),
        rule: RULE,
        ..deep_task(WIDTH)
    }
}

/// The part of the start with the given units, which take up the roots of their weights.
fn part(start: &Start, kept: &[(usize, f64)]) -> Start {
    let units = kept.iter().map(|k| k.0).collect();
    let weights = kept.iter().map(|k| k.1).collect();
    let part = Start {
        weights: vec![weights],
        units: vec![units],
        matrices: Vec::new(),
        vectors: Vec::new(),
    };
    Start {
        vectors: part.restricted(&start.vectors),
        ..part
    }
    .ordinary()
}

fn root_mean_square(values: &[f64]) -> f64 {
    (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt()
}

/// The units at the end of the run: the output of each on an input, without its multiplier.
fn functions(run: &Run, inputs: &[Vec<f64>]) -> Matrix {
    let (first, last, bias) = (&run.vectors[..INPUTS], &run.vectors[INPUTS], &run.vectors[INPUTS + 1]);
    // The columns are the units.
    Matrix::from_fn(inputs.len(), WIDTH, |i, j| {
        let input = bias[j] + first.iter().zip(&inputs[i]).map(|(w, x)| w[j] * x).sum::<f64>();
        last[j] * input.max(0.0)
    })
}

/// Weights with the same sums of the columns of `values` on few units whose sum of the functions, given in the columns
/// of `functions`, stays close to the one of all units. This is the elimination of the proof with `n` large units.
fn close_part(values: &Matrix, functions: &Matrix, n: f64) -> Vec<(usize, f64)> {
    let sums = values.columns() + 1;
    let norms: Vec<f64> = (0..WIDTH).map(|j| root_mean_square(functions.column(j))).collect();
    let total: f64 = norms.iter().sum();
    let masses: Vec<f64> = norms.iter().map(|c| 0.5 * (c / total + 1.0 / WIDTH as f64)).collect();
    let bound = 8.0 * total * total;
    let old = masses.clone();
    let mut new = masses.clone();
    let limit = |j: usize| old[j].max(1.0 / n);
    let mut free: Vec<usize> = (0..WIDTH).filter(|&j| new[j] < limit(j)).collect();
    let mut error = vec![0.0; functions.rows];
    while free.len() >= 2 * sums {
        let group: Vec<usize> = free[..2 * sums].to_vec();
        let row = |at: usize, r: usize| {
            if r + 1 == sums {
                1.0
            } else {
                values.at(group[at], r) / masses[group[at]]
            }
        };
        let mut constraints = Matrix::from_fn(group.len(), sums, row);
        for r in 0..sums {
            let size = dot(constraints.column(r), constraints.column(r)).sqrt().max(1e-300);
            constraints.column_mut(r).iter_mut().for_each(|v| *v /= size);
        }
        let basis = Factored::new(constraints, 1e-13).complement();
        let changes: Vec<Vec<f64>> = (0..basis.columns())
            .map(|b| {
                let mut change = vec![0.0; functions.rows];
                for (at, &j) in group.iter().enumerate() {
                    add(&mut change, basis.at(at, b) / masses[j], functions.column(j));
                }
                change
            })
            .collect();
        let gram: Vec<Vec<f64>> = changes.iter().map(|a| changes.iter().map(|b| dot(a, b)).collect()).collect();
        let (values, vectors) = eigen(gram);
        let least = (0..values.len()).fold(0, |a, b| if values[b] < values[a] { b } else { a });
        let mut direction = vec![0.0; group.len()];
        let mut change = vec![0.0; functions.rows];
        for (b, factor) in vectors[least].iter().enumerate() {
            add(&mut direction, *factor, basis.column(b));
            add(&mut change, *factor, &changes[b]);
        }
        let slope = 2.0 * dot(&error, &change) / functions.rows as f64
            - 2.0 * bound * group.iter().zip(&direction).map(|(&j, z)| new[j] * z).sum::<f64>();
        let sign = if slope > 0.0 { -1.0 } else { 1.0 };
        let (out, length) = group
            .iter()
            .zip(&direction)
            .enumerate()
            .filter(|(_, (_, z))| z.abs() > 1e-14)
            .map(|(at, (&j, z))| {
                let room = if sign * z > 0.0 { limit(j) - new[j] } else { new[j] };
                (at, room / z.abs())
            })
            .fold((0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
        for (&j, z) in group.iter().zip(&direction) {
            new[j] = (new[j] + length * sign * z).clamp(0.0, limit(j));
        }
        let last = group[out];
        new[last] = if sign * direction[out] > 0.0 { limit(last) } else { 0.0 };
        add(&mut error, length * sign, &change);
        free.retain(|&j| new[j] > 0.0 && new[j] < limit(j));
    }
    let mut kept: Vec<(usize, f64)> = (0..WIDTH).filter(|&j| new[j] > 0.0).map(|j| (j, new[j] / masses[j])).collect();
    correct(values, &mut kept);
    kept
}

/// Takes away the rounding errors of the sums by the smallest change of the weights.
fn correct(values: &Matrix, kept: &mut [(usize, f64)]) {
    let columns = Matrix::from_fn(kept.len(), values.columns(), |at, r| values.at(kept[at].0, r));
    let factored = Factored::new(columns.clone(), 1e-12);
    for _ in 0..3 {
        let weights: Vec<f64> = kept.iter().map(|k| k.1).collect();
        let missing: Vec<f64> = (0..values.columns())
            .map(|r| values.column(r).iter().sum::<f64>() - dot(columns.column(r), &weights))
            .collect();
        kept.iter_mut().zip(factored.with_products(&missing)).for_each(|(k, c)| k.1 += c);
    }
}

/// Weights that are not negative on the given units and give the sums of all units, if there are any: the method of
/// least squares of Lawson and Hanson. `values` has orthonormal columns.
fn fitting(values: &Matrix, units: &[usize]) -> Option<Vec<(usize, f64)>> {
    let sums = values.columns();
    let goal: Vec<f64> = (0..sums).map(|r| values.column(r).iter().sum()).collect();
    let size = dot(&goal, &goal).sqrt();
    let scale: Vec<f64> = units
        .iter()
        .map(|&j| (0..sums).map(|r| values.at(j, r).powi(2)).sum::<f64>().sqrt().max(1e-300))
        .collect();
    let column = |at: usize| -> Vec<f64> { (0..sums).map(|r| values.at(units[at], r) / scale[at]).collect() };
    let mut weights = vec![0.0; units.len()];
    let mut active: Vec<usize> = Vec::new();
    for _ in 0..20 * units.len() {
        let mut missing = goal.clone();
        active.iter().for_each(|&at| add(&mut missing, -weights[at], &column(at)));
        if dot(&missing, &missing).sqrt() < 1e-9 * size {
            return Some(active.iter().map(|&at| (units[at], weights[at] / scale[at])).collect());
        }
        let gain = |at: usize| dot(&column(at), &missing);
        let best = (0..units.len())
            .filter(|at| !active.contains(at))
            .max_by(|&a, &b| gain(a).total_cmp(&gain(b)))?;
        if gain(best) < 1e-12 * size {
            return None;
        }
        active.push(best);
        loop {
            let solution = least_squares(&active.iter().map(|&at| column(at)).collect::<Vec<_>>(), &goal);
            if solution.iter().all(|&s| s > 0.0) {
                active.iter().zip(&solution).for_each(|(&at, s)| weights[at] = *s);
                break;
            }
            let way = active
                .iter()
                .zip(&solution)
                .filter(|(_, s)| **s <= 0.0)
                .map(|(&at, s)| weights[at] / (weights[at] - s).max(1e-300))
                .fold(1.0, f64::min);
            active
                .iter()
                .zip(&solution)
                .for_each(|(&at, s)| weights[at] += way * (s - weights[at]));
            let gone: Vec<usize> = active.iter().copied().filter(|&at| weights[at] <= 1e-14 * size).collect();
            gone.iter().for_each(|&at| weights[at] = 0.0);
            active.retain(|at| !gone.contains(at));
            if gone.is_empty() || active.is_empty() {
                return None;
            }
        }
    }
    None
}

/// The coefficients of the combination of the columns that is closest to the goal, by the normal equations.
fn least_squares(columns: &[Vec<f64>], goal: &[f64]) -> Vec<f64> {
    let count = columns.len();
    let mut rows: Vec<Vec<f64>> = columns
        .iter()
        .map(|a| columns.iter().map(|b| dot(a, b)).chain([dot(a, goal)]).collect())
        .collect();
    for i in 0..count {
        let pivot = rows[i].clone();
        for (k, row) in rows.iter_mut().enumerate() {
            if k != i {
                let factor = row[i] / pivot[i];
                add(row, -factor, &pivot);
            }
        }
    }
    (0..count).map(|i| rows[i][count] / rows[i][i]).collect()
}

/// The dimension of the stream in the residual network.
const STREAM: usize = 4;

/// A residual network u + sum a relu(w u + b) on the stream u = E x, with a linear map to the output. Everything is
/// trained.
#[derive(Clone)]
struct Residual {
    /// The matrix E by rows, and then the map to the output.
    outer: Vec<Vec<f64>>,
    /// The weights w, the bias b and the weights a of each unit of the wide layer.
    units: Vec<Vec<f64>>,
}

impl Residual {
    fn new(width: usize, rng: &mut Rng) -> Residual {
        let mut normal = |count: usize, size: f64| -> Vec<f64> { (0..count).map(|_| size * rng.normal()).collect() };
        let mut outer: Vec<Vec<f64>> = (0..STREAM).map(|_| normal(INPUTS, 0.6)).collect();
        outer.push(normal(STREAM, 0.6));
        let size = 1.0 / (width as f64).sqrt();
        Residual {
            outer,
            units: (0..width).map(|_| normal(2 * STREAM + 1, size)).collect(),
        }
    }

    /// The part with the given units, which take up the roots of their multipliers.
    fn part(&self, kept: &[(usize, f64)]) -> Residual {
        let unit = |&(j, q): &(usize, f64)| self.units[j].iter().map(|w| w * q.sqrt()).collect();
        Residual {
            outer: self.outer.clone(),
            units: kept.iter().map(unit).collect(),
        }
    }
}

/// Training with momentum and weight decay on the squared loss. The result has the predictions and, for each example and
/// each of the numbers that the rest of the network gets from the layer, the shares of the units in this number.
fn train_residual(start: &Residual, task: &Task) -> (Vec<f64>, Vec<Vec<f64>>) {
    let mut now = start.clone();
    let zeros = |rows: &[Vec<f64>]| -> Vec<Vec<f64>> { rows.iter().map(|r| vec![0.0; r.len()]).collect() };
    let mut buffers = (zeros(&now.outer), zeros(&now.units));
    let (mut predictions, mut shares) = (Vec::new(), Vec::new());
    for batch in &task.batches {
        let mut change = (zeros(&now.outer), zeros(&now.units));
        for &s in batch {
            let x = &task.inputs[s];
            let stream: Vec<f64> = now.outer[..STREAM].iter().map(|row| dot(row, x)).collect();
            let signals: Vec<f64> = now
                .units
                .iter()
                .map(|unit| (dot(&unit[..STREAM], &stream) + unit[STREAM]).max(0.0))
                .collect();
            let forward: Vec<Vec<f64>> = (0..STREAM)
                .map(|e| now.units.iter().zip(&signals).map(|(unit, g)| unit[STREAM + 1 + e] * g).collect())
                .collect();
            let after: Vec<f64> = (0..STREAM).map(|e| stream[e] + forward[e].iter().sum::<f64>()).collect();
            let output = now.outer[STREAM].clone();
            let prediction = dot(&output, &after);
            predictions.push(prediction);
            let slope = (prediction - task.labels[s]) / batch.len() as f64;
            // The derivatives with respect to the input of each unit, and their shares in the one for the stream.
            let inner: Vec<f64> = now
                .units
                .iter()
                .zip(&signals)
                .map(|(unit, &g)| if g > 0.0 { slope * dot(&unit[STREAM + 1..], &output) } else { 0.0 })
                .collect();
            let backward: Vec<Vec<f64>> = (0..STREAM)
                .map(|e| now.units.iter().zip(&inner).map(|(unit, u)| unit[e] * u).collect())
                .collect();
            for e in 0..STREAM {
                add(&mut change.0[e], slope * output[e] + backward[e].iter().sum::<f64>(), x);
                change.0[STREAM][e] += slope * after[e];
            }
            for (j, change) in change.1.iter_mut().enumerate() {
                add(&mut change[..STREAM], inner[j], &stream);
                change[STREAM] += inner[j];
                add(&mut change[STREAM + 1..], slope * signals[j], &output);
            }
            shares.extend(forward);
            shares.extend(backward);
        }
        let step = |weights: &mut [Vec<f64>], buffers: &mut [Vec<f64>], change: &[Vec<f64>]| {
            for ((weights, buffer), change) in weights.iter_mut().zip(buffers).zip(change) {
                for ((w, b), c) in weights.iter_mut().zip(buffer).zip(change) {
                    *b = task.rule.momentum * *b + c + task.rule.decay * *w;
                    *w -= task.rule.rate * *b;
                }
            }
        };
        step(&mut now.outer, &mut buffers.0, &change.0);
        step(&mut now.units, &mut buffers.1, &change.1);
    }
    (predictions, shares)
}

/// `count` different units, drawn at random.
fn drawn(rng: &mut Rng, count: usize) -> Vec<usize> {
    let mut units: Vec<usize> = Vec::new();
    while units.len() < count {
        let unit = (rng.uniform() * WIDTH as f64) as usize % WIDTH;
        if !units.contains(&unit) {
            units.push(unit);
        }
    }
    units
}

fn run() -> Vec<Finding> {
    let task = &task();
    let start = perceptron_start(&[WIDTH], INPUTS, 3);
    let mut machine = Machine::new(&start);
    let wide = perceptron(&mut machine, task);
    // The terms of the units in the predictions of the run, one column for each prediction.
    let terms = |count: usize| Matrix {
        rows: WIDTH,
        data: machine.sums[..count].iter().flat_map(|(_, terms)| terms.iter().copied()).collect(),
    };
    let values = terms(COUNT);
    let mut findings = Vec::new();
    let mut add = |name: String, value: f64, expected: Expected| findings.push(Finding { name, value, expected });
    let train = |kept: &[(usize, f64)]| {
        let run = perceptron(&mut Machine::new(&part(&start, kept)), task);
        let gap: Vec<f64> = run.predictions.iter().zip(&wide.predictions).map(|(a, b)| a - b).collect();
        let worst = difference(&run.predictions[..COUNT], &wide.predictions[..COUNT]);
        (worst, root_mean_square(&gap[COUNT + SAMPLE..]))
    };
    let still_rule = Rule {
        rate: 0.0,
        momentum: 0.0,
        decay: 0.0,
        ..RULE
    };
    let still = perceptron(
        &mut Machine::new(&start),
        &Task {
            rule: still_rule,
            ..task.clone()
        },
    );
    let changes: Vec<f64> = wide.predictions[COUNT..]
        .iter()
        .zip(&still.predictions[COUNT..])
        .map(|(a, b)| a - b)
        .collect();
    add(
        "change of the predictions of the wide network on fresh inputs by the training".into(),
        root_mean_square(&changes),
        Expected::AtLeast(0.2),
    );
    add(
        "size of the predictions of the wide network on fresh inputs".into(),
        root_mean_square(&wide.predictions[COUNT..]),
        Expected::AtLeast(0.2),
    );
    let kept = few_units(&values, &[1.0; WIDTH], &[]);
    let (worst, fresh) = train(&kept);
    add("smallest part: units".into(), kept.len() as f64, Expected::AtMost(COUNT as f64));
    add(
        "smallest part: largest difference of the predictions in training".into(),
        worst,
        Expected::AtMost(1e-10),
    );
    add(
        "smallest part: difference on fresh inputs at the end".into(),
        fresh,
        Expected::AtMost(10.0),
    );
    let functions = functions(&wide, &task.fresh[..SAMPLE]);
    let total: f64 = (0..WIDTH).map(|j| root_mean_square(functions.column(j))).sum();
    let mut rng = Rng::new(5);
    for n in [50.0, 200.0, 800.0] {
        let kept = close_part(&values, &functions, n);
        let (worst, fresh) = train(&kept);
        add(
            format!("part with N = {n}: units"),
            kept.len() as f64,
            Expected::AtMost(n + 2.0 * COUNT as f64),
        );
        add(
            format!("part with N = {n}: largest difference of the predictions in training"),
            worst,
            Expected::AtMost(1e-10),
        );
        add(
            format!("part with N = {n}: difference on fresh inputs at the end"),
            fresh,
            Expected::AtMost(2.0 * total * (2.0 / n).sqrt()),
        );
        let count = kept.len();
        let equal =
            |rng: &mut Rng| -> Vec<(usize, f64)> { drawn(rng, count).into_iter().map(|j| (j, WIDTH as f64 / count as f64)).collect() };
        let runs: Vec<(f64, f64)> = (0..DRAWS).map(|_| train(&equal(&mut rng))).collect();
        let middle = |mut values: Vec<f64>| {
            values.sort_by(f64::total_cmp);
            values[DRAWS / 2]
        };
        add(
            format!("random part of the same size with equal multipliers, N = {n}: largest difference in training"),
            middle(runs.iter().map(|r| r.0).collect()),
            Expected::AtLeast(0.01),
        );
        add(
            format!("random part of the same size with equal multipliers, N = {n}: difference on fresh inputs"),
            middle(runs.iter().map(|r| r.1).collect()),
            Expected::AtLeast(0.01),
        );
    }
    // Coordinates in which the terms of all units have orthonormal columns.
    let factored = Factored::new(values.clone(), 1e-12);
    let rank = factored.rank();
    let mut coordinates = Matrix::from_fn(WIDTH, rank, |j, r| if j == r { 1.0 } else { 0.0 });
    (0..rank).for_each(|r| factored.rotate(coordinates.column_mut(r)));
    for count in (26..=74).step_by(6) {
        let hits = (0..SHARES)
            .filter(|_| fitting(&coordinates, &drawn(&mut rng, count)).is_some())
            .count();
        let expected = match count {
            ..=32 => Expected::AtMost(0.3),
            62.. => Expected::AtLeast(0.9),
            _ => Expected::AtLeast(0.05),
        };
        add(
            format!("share of the random parts of {count} units that repeat the run exactly with the right multipliers"),
            hits as f64 / SHARES as f64,
            expected,
        );
    }
    let kept = (0..100)
        .find_map(|_| fitting(&coordinates, &drawn(&mut rng, 80)))
        .unwrap_or_default();
    let (worst, _) = train(&kept);
    add(
        "random part of 80 units with the right multipliers: largest difference in training".into(),
        worst,
        Expected::AtMost(1e-6),
    );
    let start = Residual::new(WIDTH, &mut Rng::new(7));
    let task = &Task {
        rule: Rule { rate: 0.05, ..RULE },
        ..task.clone()
    };
    let (predictions, shares) = train_residual(&start, task);
    let still = Task {
        rule: still_rule,
        ..task.clone()
    };
    let (before, _) = train_residual(&start, &still);
    let shares = Matrix {
        rows: WIDTH,
        data: shares.concat(),
    };
    let kept = few_units(&shares, &[1.0; WIDTH], &[]);
    let (again, _) = train_residual(&start.part(&kept), task);
    add(
        "residual network: largest change of a prediction by the training".into(),
        difference(&predictions, &before),
        Expected::AtLeast(0.2),
    );
    add(
        "residual network: units of the part".into(),
        kept.len() as f64,
        Expected::AtMost((2 * STREAM * COUNT) as f64),
    );
    add(
        "residual network: largest difference of the predictions in training".into(),
        difference(&again, &predictions),
        Expected::AtMost(1e-10),
    );
    findings
}
