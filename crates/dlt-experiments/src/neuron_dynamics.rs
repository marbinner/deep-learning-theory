//! One neuron that follows given curves and all solutions of a differential equation while it is trained, and a small
//! network whose hidden weights follow given curves.

use std::collections::BTreeMap;
use std::thread;

use dlt_figures::rng::Rng;

use crate::narrow_twin::{Factored, Matrix, add, dot, largest};
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-that-follows-a-flow",
    title: "Neurons that follow given curves and a chaotic flow while they are trained",
    method: "The first neuron has the hyperbolic tangent, three weights and the start (0, 0, 1). Its prediction on the test input \
             (1, 0, 0) should follow 0.6 sin(3t), and in a second run 0.9 (s(t) - s(0)) / (1 - s(0)) with the logistic function \
             s(t) of 6 (t - 2), for the times from 0 to 3. The second weight is a clock with the speed 2, and the third should stay \
             at one. The inputs have 24 random directions, which have a product of at least 0.1 with all weights near both \
             curves, and for each direction 122 lengths, which begin at 1e-13 and grow by the factor exp(0.3). All inputs have the \
             same weight in the loss. The label of an input is a probability, the mean of labels 0 and 1. It is one half for \
             lengths below 0.05 and above 40. For the other 552 inputs the changes from one half are the solution of a \
             least-squares problem: minus the gradient of the sum of the changes times the outputs has to be near the gradient \
             of a wanted function at 100 times from -0.02 to 3.02 and, for each time, at five points: on the curve and at the \
             distance 0.02 from it in the first and in the third weight. The wanted function is minus the integral of the \
             squared velocity, plus 5 times the squared distance at a fixed clock, minus the product of this distance with \
             the velocity. The sum of the squares of the changes times 1e-10 is added. All changes for both runs are divided by \
             one number, so that the largest is one half, and the gradient flow is multiplied by this number. It is solved by the \
             implicit Runge-Kutta method of Radau with three stages and order five and 3000 equal steps. Plain gradient descent \
             with 3000 equal steps is used too, also with labels that have random normal errors, with five draws of the errors for each \
             of the two functions. Second, a network with three \
             hidden units, the hyperbolic tangent, three weights for each unit and weights to the output that start at one is \
             trained until the time 2. The first weight of the unit j = 0, 1, 2 should be 0.9 (j - 1) + 0.3 sin((3 + j) t + j). \
             The training set has 500 examples. Their first two inputs are normal numbers with the standard deviation 2. The third \
             is chosen such that the product with the weights at a random one of the points of the fit is a standard normal \
             number. The labels are fitted to the wanted values and gradients of one function near the three curves, as in \
             the proof, at 120 times and at the distance 0.01, with the factor 20 for the squared distance and the weight 5 for the \
             values. They are multiplied by a million, and the loss, half of the sum of the squared errors, is divided by a million, \
             so that the squares of the outputs have little effect. There are 2000 steps. Third, a neuron with the activation sine \
             plus cosine and 16 weights follows the flow of Arnold, Beltrami and Childress with the factors sqrt(3), sqrt(2) and 1 \
             in three variables. Its other weights are a clock that starts at zero and four weights for each variable s, which \
             start at cos s, sin s, cos s and -sin s. So the start does not depend on the flow. The surface of the proof has 80 \
             turns in the time of two pi. The examples are not fitted. The function whose \
             gradient flow is wanted is minus the clock times one plus six times the squared number of turns, plus 200 times the \
             squared distance of the last 12 weights from the surface, minus the product of this distance with the velocity on the \
             surface. It is a sum of waves, of products of one weight and a wave, and of squares. Products, squares and the clock \
             are written as differences of waves with the length 0.003. Each wave is made by two examples with opposite inputs, \
             for which the sum of the squares of the outputs is constant. The labels are divided by the largest one, and the loss, \
             half of the sum of the squared errors, is multiplied by it. There are twelve starts, the first at (0.3, 1, 2) and the \
             others random between -pi and pi, and one more at a distance of 0.0001 from the first. The first was chosen because \
             solutions separate fast there; the solutions of the equation are computed for such a second start for all twelve. The time is 10, with 3000 \
             steps. The solutions of the differential equation are computed with the same method and the same steps.",
    file: file!(),
    run,
};

/// The steps of the method of Radau with three stages and order five.
const STAGES: usize = 3;

/// Solves the equations with the given matrix by elimination with row exchanges. The matrix is a list of rows.
struct Eliminated {
    rows: Vec<Vec<f64>>,
    order: Vec<usize>,
}

impl Eliminated {
    fn new(mut rows: Vec<Vec<f64>>) -> Eliminated {
        let size = rows.len();
        let mut order: Vec<usize> = (0..size).collect();
        for k in 0..size {
            let best = (k..size).fold(k, |a, b| if rows[b][k].abs() > rows[a][k].abs() { b } else { a });
            rows.swap(k, best);
            order.swap(k, best);
            let (above, below) = rows.split_at_mut(k + 1);
            let pivot = &above[k];
            for row in below {
                let factor = row[k] / pivot[k];
                row[k] = factor;
                add(&mut row[k + 1..], -factor, &pivot[k + 1..]);
            }
        }
        Eliminated { rows, order }
    }

    fn solve(&self, right: &[f64]) -> Vec<f64> {
        let mut result: Vec<f64> = self.order.iter().map(|&i| right[i]).collect();
        for i in 0..result.len() {
            result[i] -= dot(&self.rows[i][..i], &result[..i]);
        }
        for i in (0..result.len()).rev() {
            result[i] = (result[i] - dot(&self.rows[i][i + 1..], &result[i + 1..])) / self.rows[i][i];
        }
        result
    }
}

/// The states of the solution of `w' = field(w)` at the start and after each of `steps` equal steps.
fn solution(field: &dyn Fn(&[f64]) -> Vec<f64>, start: &[f64], time: f64, steps: usize) -> Vec<Vec<f64>> {
    let root = 6.0_f64.sqrt();
    let table = [
        [
            (88.0 - 7.0 * root) / 360.0,
            (296.0 - 169.0 * root) / 1800.0,
            (3.0 * root - 2.0) / 225.0,
        ],
        [
            (296.0 + 169.0 * root) / 1800.0,
            (88.0 + 7.0 * root) / 360.0,
            (-2.0 - 3.0 * root) / 225.0,
        ],
        [(16.0 - root) / 36.0, (16.0 + root) / 36.0, 1.0 / 9.0],
    ];
    let (size, step) = (start.len(), time / steps as f64);
    let mut states = vec![start.to_vec()];
    for _ in 0..steps {
        let state = states[states.len() - 1].clone();
        let moved = |by: &[f64]| pairs(&state, by, |a, b| a + b);
        let columns: Vec<Vec<f64>> = (0..size)
            .map(|j| {
                let length = 1e-6 * (1.0 + state[j].abs());
                let ends = [length, -length].map(|x| {
                    let mut other = state.clone();
                    other[j] += x;
                    field(&other)
                });
                pairs(&ends[0], &ends[1], |a, b| (a - b) / (2.0 * length))
            })
            .collect();
        let rows = (0..STAGES * size).map(|r| {
            let entry = |c: usize| {
                let factor = step * table[r / size][c / size];
                f64::from(u8::from(r == c)) - factor * columns[c % size][r % size]
            };
            (0..STAGES * size).map(entry).collect()
        });
        let eliminated = Eliminated::new(rows.collect());
        let mut stages = vec![0.0; STAGES * size];
        let mut found = false;
        for _ in 0..12 {
            let slopes: Vec<Vec<f64>> = stages.chunks(size).map(|by| field(&moved(by))).collect();
            let missing: Vec<f64> = (0..STAGES * size)
                .map(|r| {
                    let slope: f64 = (0..STAGES).map(|s| table[r / size][s] * slopes[s][r % size]).sum();
                    step * slope - stages[r]
                })
                .collect();
            let change = eliminated.solve(&missing);
            add(&mut stages, 1.0, &change);
            found = largest(change.iter().copied()) < 1e-9 * (1.0 + largest(state.iter().copied()));
            if found {
                break;
            }
        }
        if !found {
            stages.fill(f64::NAN);
        }
        states.push(moved(&stages[(STAGES - 1) * size..]));
    }
    states
}

fn pairs(a: &[f64], b: &[f64], f: impl Fn(f64, f64) -> f64) -> Vec<f64> {
    a.iter().zip(b).map(|(&a, &b)| f(a, b)).collect()
}

/// The value and the derivative of an activation.
type Activation = fn(f64) -> [f64; 2];

fn tanh(z: f64) -> [f64; 2] {
    let value = z.tanh();
    [value, 1.0 - value * value]
}

fn wave(z: f64) -> [f64; 2] {
    let (sin, cos) = z.sin_cos();
    [sin + cos, cos - sin]
}

/// The training set. The columns of the matrix are the inputs.
struct Examples {
    inputs: Matrix,
    labels: Vec<f64>,
}

/// The negative gradient of half the sum of the squared errors of one neuron.
fn descent(examples: &Examples, activation: Activation, weights: &[f64]) -> Vec<f64> {
    let mut result = vec![0.0; weights.len()];
    for (i, label) in examples.labels.iter().enumerate() {
        let input = examples.inputs.column(i);
        let [value, slope] = activation(dot(input, weights));
        add(&mut result, (label - value) * slope, input);
    }
    result
}

/// The same for a network with one hidden layer of units with three weights each, times a learning rate. The state has
/// the weights to the output first.
fn network_descent(examples: &Examples, rate: f64, state: &[f64]) -> Vec<f64> {
    let units = state.len() / 4;
    let (outer, inner) = state.split_at(units);
    let mut result = vec![0.0; state.len()];
    for (i, label) in examples.labels.iter().enumerate() {
        let input = examples.inputs.column(i);
        let values: Vec<[f64; 2]> = inner.chunks(3).map(|w| tanh(dot(input, w))).collect();
        let error = rate * (label - outer.iter().zip(&values).map(|(a, v)| a * v[0]).sum::<f64>());
        for (j, [value, slope]) in values.iter().enumerate() {
            result[j] += error * value;
            add(&mut result[units + 3 * j..units + 3 * j + 3], error * outer[j] * slope, input);
        }
    }
    result
}

/// What a function of three weights has to be at one point: its value and its gradient.
struct Wanted {
    point: [f64; 3],
    value: f64,
    gradient: [f64; 3],
}

/// The strip around a curve in which a function is prescribed: its width, the force back to the curve, and the speed of
/// the second weight, which is a clock.
struct Strip {
    width: f64,
    pull: f64,
    speed: f64,
}

impl Strip {
    /// Points in the strip around the curve with the weights `(curve, speed * time, 1)`. The outer weight of the unit is
    /// `outer`, with its derivative. For one neuron it stays at one, and the value is not used.
    fn at(&self, curve: &[f64; 3], time: f64, outer: [f64; 2]) -> Vec<Wanted> {
        let ([x, v, a], [b, db], pull) = (*curve, outer, self.pull);
        [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]]
            .iter()
            .map(|[o, e]| {
                let (o, e) = (o * self.width, e * self.width);
                let along = -self.speed.powi(2) / b - pull * o * v - o * a / b + o * v * db / (b * b);
                Wanted {
                    point: [x + o, self.speed * time, 1.0 + e],
                    value: 0.5 * pull * (o * o + e * e) - db - o * v / b,
                    gradient: [pull * o - v / b, along / self.speed, pull * e],
                }
            })
            .collect()
    }
}

/// The factors for which the sum of the factors times the columns is nearest to the goal. The squares of the factors,
/// times the square of `damping`, are added to the squares of the errors. The columns get the length one before if
/// `scaled` is true.
fn nearest(rows: usize, columns: usize, entry: impl Fn(usize, usize) -> f64, goal: &[f64], damping: f64, scaled: bool) -> Vec<f64> {
    let extra = if damping > 0.0 { columns } else { 0 };
    let all = |r: usize, m: usize| match r.checked_sub(rows) {
        None => entry(r, m),
        Some(at) => damping * f64::from(u8::from(at == m)),
    };
    let mut matrix = Matrix::from_fn(rows + extra, columns, all);
    let size = |m: usize| {
        if scaled {
            dot(matrix.column(m), matrix.column(m)).sqrt()
        } else {
            1.0
        }
    };
    let sizes: Vec<f64> = (0..columns).map(size).collect();
    for (m, size) in sizes.iter().enumerate() {
        matrix.column_mut(m).iter_mut().for_each(|x| *x /= size);
    }
    let goal = [goal, &vec![0.0; extra]].concat();
    pairs(&Factored::new(matrix, 1e-10).nearest(&goal), &sizes, |a, b| a / b)
}

fn finding(name: &str, value: f64, expected: Expected) -> Finding {
    Finding {
        name: name.to_string(),
        value,
        expected,
    }
}

/// The two functions that the prediction on the test input follows, with two derivatives. The first one goes up and down.
/// The second one waits and then jumps.
fn goal(which: usize, t: f64) -> [f64; 3] {
    if which == 0 {
        let (sin, cos) = (3.0 * t).sin_cos();
        return [0.6 * sin, 1.8 * cos, -5.4 * sin];
    }
    let step = |t: f64| 1.0 / (1.0 + (6.0 * (2.0 - t)).exp());
    let (s, start) = (step(t), step(0.0));
    let size = 0.9 / (1.0 - start);
    let slope = 6.0 * s * (1.0 - s);
    [size * (s - start), size * slope, size * 6.0 * slope * (1.0 - 2.0 * s)]
}

/// The predictions that the figure shows, at 21 equal distances from the start to the end.
const SHOWN: [[f64; 21]; 2] = [
    [
        0.000, 0.261, 0.470, 0.585, 0.585, 0.467, 0.257, -0.005, -0.266, -0.473, -0.587, -0.583, -0.465, -0.253, 0.010, 0.268, 0.476,
        0.586, 0.579, 0.459, 0.244,
    ],
    [
        0.000, 0.000, -0.001, 0.000, 0.001, 0.003, 0.004, 0.005, 0.008, 0.017, 0.042, 0.100, 0.210, 0.383, 0.581, 0.736, 0.825, 0.868,
        0.887, 0.895, 0.898,
    ],
];

/// The inverse of the hyperbolic tangent on a curve, with two derivatives.
fn before_tanh([h, v, a]: [f64; 3]) -> [f64; 3] {
    let s = 1.0 / (1.0 - h * h);
    [h.atanh(), v * s, a * s + 2.0 * h * v * v * s * s]
}

/// One neuron with the same inputs and two rules for the labels, which are between zero and one.
fn two_labels() -> Vec<Finding> {
    const TIME: f64 = 3.0;
    const STEPS: usize = 3000;
    const POINTS: usize = 100;
    const DIRECTIONS: usize = 24;
    let strip = Strip {
        width: 0.02,
        pull: 10.0,
        speed: 2.0,
    };
    let wanted = [0, 1].map(|which| {
        let times = (0..POINTS).map(|i| -0.02 + (TIME + 0.04) * i as f64 / (POINTS - 1) as f64);
        let points = times.flat_map(|t| strip.at(&before_tanh(goal(which, t)), t, [1.0, 0.0]));
        points.collect::<Vec<Wanted>>()
    });
    // Directions that have a product of at least 0.1 with all weights near the two curves.
    let mut rng = Rng::new(0);
    let mut directions: Vec<[f64; 3]> = Vec::new();
    while directions.len() < DIRECTIONS {
        let vector = [0; 3].map(|_| rng.normal());
        let size = dot(&vector, &vector).sqrt();
        let unit = vector.map(|x| x / size);
        if wanted.iter().flatten().all(|w| dot(&unit, &w.point) > 0.1) {
            directions.push(unit);
        }
    }
    let lengths: Vec<f64> = (0..122).map(|i| 1e-13 * (0.3 * f64::from(i)).exp()).collect();
    let used: Vec<usize> = (0..lengths.len()).filter(|&i| lengths[i] > 0.05 && lengths[i] < 40.0).collect();
    let inputs = Matrix::from_fn(3, DIRECTIONS * lengths.len(), |i, m| {
        lengths[m % lengths.len()] * directions[m / lengths.len()][i]
    });
    let changed: Vec<usize> = (0..DIRECTIONS)
        .flat_map(|k| used.iter().map(move |i| (k, i)).collect::<Vec<_>>())
        .map(|(k, i)| k * lengths.len() + i)
        .collect();
    // The changes of the labels from one half for which the sum of their products with the outputs has the wanted
    // negative gradient.
    let changes = wanted.each_ref().map(|wanted| {
        let goal: Vec<f64> = wanted.iter().flat_map(|w| w.gradient.map(|g| -g)).collect();
        let entry = |r: usize, m: usize| {
            let input = inputs.column(changed[m]);
            tanh(dot(input, &wanted[r / 3].point))[1] * input[r % 3]
        };
        nearest(goal.len(), changed.len(), entry, &goal, 1e-5, false)
    });
    // The largest change is a half.
    let scale = 2.0 * largest(changes.iter().flatten().copied());
    let none = vec![0.0; changed.len()];
    let runs = [&changes[0], &changes[1], &none].map(|change| {
        let mut labels = vec![0.5; inputs.columns()];
        for (&m, change) in changed.iter().zip(change) {
            labels[m] += change / scale;
        }
        let examples = Examples {
            inputs: inputs.clone(),
            labels,
        };
        let field = |w: &[f64]| descent(&examples, tanh, w).iter().map(|x| scale * x).collect();
        let states = solution(&field, &[0.0, 0.0, 1.0], TIME, STEPS);
        (states.iter().map(|w| w[0].tanh()).collect::<Vec<f64>>(), examples.labels)
    });
    let error = |which: usize| {
        let exact = |i: usize| goal(which, TIME * i as f64 / STEPS as f64)[0];
        largest(runs[which].0.iter().enumerate().map(|(i, prediction)| prediction - exact(i)))
    };
    // Gradient descent for both label rules, with random errors of the labels.
    let descended = |which: usize, errors: f64, seed: u64| {
        let mut rng = Rng::new(seed);
        let labels = runs[which].1.iter().map(|y| y + errors * rng.normal()).collect();
        let examples = Examples {
            inputs: inputs.clone(),
            labels,
        };
        let mut weights = vec![0.0, 0.0, 1.0];
        let mut worst = 0.0_f64;
        for i in 1..=STEPS {
            let step = descent(&examples, tanh, &weights);
            add(&mut weights, scale * TIME / STEPS as f64, &step);
            worst = worst.max((weights[0].tanh() - goal(which, TIME * i as f64 / STEPS as f64)[0]).abs());
        }
        worst
    };
    let median = |errors: f64| {
        let mut all: Vec<f64> = (0..10).map(|i| descended(i % 2, errors, 9 + i as u64)).collect();
        all.sort_by(f64::total_cmp);
        (all[4] + all[5]) / 2.0
    };
    let labels = || runs.iter().flat_map(|run| run.1.iter().copied());
    vec![
        finding(
            "neuron with 3 weights: examples",
            inputs.columns() as f64,
            Expected::Near {
                value: 2928.0,
                within: 0.0,
            },
        ),
        finding(
            "neuron with 3 weights: smallest label",
            labels().fold(1.0, f64::min),
            Expected::AtLeast(0.0),
        ),
        finding(
            "neuron with 3 weights: largest label",
            labels().fold(0.0, f64::max),
            Expected::AtMost(1.0),
        ),
        finding(
            "neuron with 3 weights: learning rate for the mean loss",
            scale * inputs.columns() as f64,
            Expected::Near {
                value: 1.3e8,
                within: 0.1e8,
            },
        ),
        finding(
            "neuron with 3 weights: largest distance of its prediction from the first function",
            error(0),
            Expected::AtMost(0.004),
        ),
        finding(
            "neuron with 3 weights: largest distance of its prediction from the second function",
            error(1),
            Expected::AtMost(0.004),
        ),
        finding(
            "neuron with 3 weights and the second labels: prediction at half of the time",
            runs[1].0[STEPS / 2],
            Expected::AtMost(0.05),
        ),
        finding(
            "neuron with 3 weights and the second labels: prediction at the end",
            runs[1].0[STEPS],
            Expected::AtLeast(0.89),
        ),
        finding(
            "neuron with 3 weights: the same two distances for gradient descent, the larger one",
            descended(0, 0.0, 0).max(descended(1, 0.0, 0)),
            Expected::AtMost(0.003),
        ),
        finding(
            "neuron with 3 weights: gradient descent, random errors of the size 1e-7 in the labels, median of 10 distances",
            median(1e-7),
            Expected::Near { value: 0.02, within: 0.01 },
        ),
        finding(
            "neuron with 3 weights: gradient descent, random errors of the size 1e-6 in the labels, median of 10 distances",
            median(1e-6),
            Expected::AtLeast(0.1),
        ),
        finding(
            "neuron with 3 weights: largest difference of the runs from the numbers in the figure",
            largest((0..21).flat_map(|k| [0, 1].map(|i| runs[i].0[k * STEPS / 20] - SHOWN[i][k]))),
            Expected::AtMost(0.0005),
        ),
        finding(
            "neuron with 3 weights and all labels one half: largest prediction",
            largest(runs[2].0.iter().copied()),
            Expected::AtMost(1e-4),
        ),
    ]
}

fn network() -> Vec<Finding> {
    const TIME: f64 = 2.0;
    const UNITS: usize = 3;
    const POINTS: usize = 120;
    let curve = |j: usize, t: f64| {
        let (j, frequency) = (j as f64, 3.0 + j as f64);
        let (sin, cos) = (frequency * t + j).sin_cos();
        [
            0.9 * (j - 1.0) + 0.3 * sin,
            0.3 * frequency * cos,
            -0.3 * frequency * frequency * sin,
        ]
    };
    let strip = Strip {
        width: 0.01,
        pull: 40.0,
        speed: 1.0,
    };
    let mut wanted = Vec::new();
    let mut start = vec![1.0; UNITS];
    for j in 0..UNITS {
        // The weight to the output solves b'' = (1 + v^2) / b, with one and the slope zero at the start.
        let outer = |q: &[f64]| vec![q[1], (1.0 + curve(j, q[2])[1].powi(2)) / q[0], 1.0];
        let before = solution(&|q| outer(q).iter().map(|x| -x).collect(), &[1.0, 0.0, 0.0], 0.02, 20);
        let states = solution(&outer, &before[20], TIME + 0.04, POINTS - 1);
        wanted.extend(states.iter().flat_map(|q| strip.at(&curve(j, q[2]), q[2], [q[0], q[1]])));
    }
    (0..UNITS).for_each(|j| start.extend([curve(j, 0.0)[0], 0.0, 1.0]));
    // The inputs are random. The products with the weights at a random point of the strips are standard normal numbers.
    let mut rng = Rng::new(4);
    let columns = (0..500).map(|_| {
        let point = wanted[(rng.uniform() * wanted.len() as f64) as usize % wanted.len()].point;
        let input = [rng.normal() * 2.0, rng.normal() * 2.0];
        [input[0], input[1], rng.normal() - input[0] * point[0] - input[1] * point[1]]
    });
    let columns: Vec<[f64; 3]> = columns.collect();
    let inputs = Matrix::from_fn(3, columns.len(), |i, m| columns[m][i]);
    // The sum of the labels times the outputs is fitted to the negative wanted function and its gradient.
    let goal = wanted
        .iter()
        .flat_map(|w| [-w.gradient[0], -w.gradient[1], -w.gradient[2], -5.0 * w.value]);
    let goal: Vec<f64> = goal.collect();
    let entry = |r: usize, m: usize| {
        let input = inputs.column(m);
        let [value, slope] = tanh(dot(input, &wanted[r / 4].point));
        if r % 4 < 3 { slope * input[r % 4] } else { 5.0 * value }
    };
    let mut labels = nearest(goal.len(), columns.len(), entry, &goal, 0.0, true);
    let rate = 1e-6;
    labels.iter_mut().for_each(|y| *y /= rate);
    let examples = Examples { inputs, labels };
    let states = solution(&|w| network_descent(&examples, rate, w), &start, TIME, 2000);
    let errors = (0..=2000).flat_map(|i| {
        let state = &states[i];
        (0..UNITS).map(move |j| state[UNITS + 3 * j] - curve(j, TIME * i as f64 / 2000.0)[0])
    });
    vec![
        finding(
            "network with 3 hidden units: largest distance of the first weight of a unit from its given function",
            largest(errors),
            Expected::AtMost(0.0023),
        ),
        finding(
            "network with 3 hidden units: largest label",
            largest(examples.labels.iter().copied()),
            Expected::Near {
                value: 1.92e11,
                within: 0.2e11,
            },
        ),
    ]
}

/// A sum of waves in three positions and the clock: the factor of the exponential of each frequency, as a complex number.
#[derive(Clone, Default)]
struct Waves(BTreeMap<[i32; 4], [f64; 2]>);

impl Waves {
    /// The cosine of the frequency times `cos` plus its sine times `sin`.
    fn new(frequency: [i32; 4], cos: f64, sin: f64) -> Waves {
        let mut result = Waves::default();
        result.put(frequency, [cos / 2.0, -sin / 2.0]);
        result.put(frequency.map(|k| -k), [cos / 2.0, sin / 2.0]);
        result
    }

    fn put(&mut self, frequency: [i32; 4], factor: [f64; 2]) {
        let entry = self.0.entry(frequency).or_default();
        entry[0] += factor[0];
        entry[1] += factor[1];
    }

    fn plus(&self, scale: f64, other: &Waves) -> Waves {
        let mut result = self.clone();
        other.0.iter().for_each(|(k, z)| result.put(*k, z.map(|x| scale * x)));
        result
    }

    fn times(&self, other: &Waves) -> Waves {
        let mut result = Waves::default();
        for (k, a) in &self.0 {
            for (l, b) in &other.0 {
                let sum = [k[0] + l[0], k[1] + l[1], k[2] + l[2], k[3] + l[3]];
                result.put(sum, [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]);
            }
        }
        result
    }

    fn derivative(&self, variable: usize) -> Waves {
        let turned = self.0.iter().map(|(k, z)| {
            let k_i = f64::from(k[variable]);
            (*k, [-k_i * z[1], k_i * z[0]])
        });
        Waves(turned.collect())
    }

    /// The frequencies, one of each pair of opposite ones, with the factors of the cosine and the sine.
    fn real(&self) -> impl Iterator<Item = ([i32; 4], f64, f64)> + '_ {
        let half = self.0.iter().filter(|(k, z)| **k > [0; 4] && z[0].hypot(z[1]) > 1e-13);
        half.map(|(k, z)| (*k, 2.0 * z[0], -2.0 * z[1]))
    }
}

/// The factors of the flow of Arnold, Beltrami and Childress.
const FLOW: [f64; 3] = [1.732_050_807_568_877_2, std::f64::consts::SQRT_2, 1.0];
/// How often the pairs of weights turn in the time of two pi, and the force back to the surface.
const TURNS: i32 = 80;
const FORCE: f64 = 400.0;
/// The length in the finite differences that make products of a weight and a wave.
const LENGTH: f64 = 0.003;

fn flow(x: &[f64]) -> Vec<f64> {
    let [a, b, c] = FLOW;
    vec![
        a * x[2].sin() + c * x[1].cos(),
        b * x[0].sin() + a * x[2].cos(),
        c * x[1].sin() + b * x[0].cos(),
    ]
}

/// The training set for the activation sine plus cosine.
fn flow_examples() -> Examples {
    let unit = |i: usize| std::array::from_fn(|j| i32::from(i == j));
    let [a, b, c] = FLOW;
    let field = [
        Waves::new(unit(2), 0.0, a).plus(1.0, &Waves::new(unit(1), c, 0.0)),
        Waves::new(unit(0), 0.0, b).plus(1.0, &Waves::new(unit(2), a, 0.0)),
        Waves::new(unit(1), 0.0, c).plus(1.0, &Waves::new(unit(0), b, 0.0)),
    ];
    let mut waves = Vec::new();
    for (i, part) in field.iter().enumerate() {
        for sign in [1, -1] {
            let size = Waves::new([0; 4], 1.0, 0.0).plus(-0.75 * f64::from(sign) / f64::from(TURNS), part);
            let mut frequency = unit(i).map(|k| sign * k);
            frequency[3] = TURNS;
            waves.push(size.times(&Waves::new(frequency, 1.0, 0.0)));
            waves.push(size.times(&Waves::new(frequency, 0.0, 1.0)));
        }
    }
    // The change of each wave along the flow.
    let along = |wave: &Waves| {
        let start = wave.derivative(3);
        (0..3).fold(start, |sum, i| sum.plus(1.0, &wave.derivative(i).times(&field[i])))
    };
    let speed = 1.0 + 6.0 * f64::from(TURNS * TURNS);
    let mut inputs: BTreeMap<Vec<i64>, (Vec<f64>, [f64; 2])> = BTreeMap::new();
    let mut put = |frequency: [i32; 4], other: Option<(usize, f64)>, clock: f64, cos: f64, sin: f64| {
        let mut input: Vec<f64> = frequency.iter().map(|&k| f64::from(k)).collect();
        input[3] += clock;
        input.resize(16, 0.0);
        if let Some((j, length)) = other {
            input[4 + j] = length;
        }
        let key = input.iter().map(|x| (x * 1e6).round() as i64).collect();
        let entry = inputs.entry(key).or_insert((input, [0.0; 2]));
        entry.1[0] += cos;
        entry.1[1] += sin;
    };
    put([0; 4], None, LENGTH, 0.0, -speed / LENGTH);
    let mut alone = Waves::default();
    for (j, wave) in waves.iter().enumerate() {
        let change = along(wave);
        alone = alone.plus(FORCE / 2.0, &wave.times(wave)).plus(1.0, &wave.times(&change));
        put([0; 4], Some((j, LENGTH)), 0.0, -FORCE / (LENGTH * LENGTH), 0.0);
        for (frequency, cos, sin) in wave.plus(1.0 / FORCE, &change).real() {
            let (cos, sin) = (-FORCE * cos / (2.0 * LENGTH), -FORCE * sin / (2.0 * LENGTH));
            put(frequency, Some((j, LENGTH)), 0.0, -sin, cos);
            put(frequency, Some((j, -LENGTH)), 0.0, sin, -cos);
        }
    }
    for (frequency, cos, sin) in alone.real() {
        put(frequency, None, 0.0, cos, sin);
    }
    // The function is a sum of cosines and sines. An example for each input and one for its negative give both.
    let both = inputs.values().flat_map(|(input, [cos, sin])| {
        let opposite: Vec<f64> = input.iter().map(|x| -x).collect();
        [(input.clone(), -(cos + sin) / 2.0), (opposite, -(cos - sin) / 2.0)]
    });
    let (columns, labels): (Vec<Vec<f64>>, Vec<f64>) = both.unzip();
    let inputs = Matrix::from_fn(16, columns.len(), |i, m| columns[m][i]);
    Examples { inputs, labels }
}

fn chaos() -> Vec<Finding> {
    const TIME: f64 = 10.0;
    const STEPS: usize = 3000;
    const APART: f64 = 1e-4;
    const RUNS: usize = 12;
    let mut examples = flow_examples();
    // The squares of the outputs have a constant sum, so the labels can be divided by a number if the loss is multiplied
    // by it.
    let scale = largest(examples.labels.iter().copied());
    examples.labels.iter_mut().for_each(|y| *y /= scale);
    let mut rng = Rng::new(5);
    let mut starts = vec![vec![0.3, 1.0, 2.0]];
    starts.extend((1..RUNS).map(|_| (0..3).map(|_| std::f64::consts::PI * (2.0 * rng.uniform() - 1.0)).collect()));
    starts.push(vec![0.3 + APART, 1.0, 2.0]);
    let runs = |start: &Vec<f64>| {
        // The start is the same for every differential equation.
        let mut weights = [start.as_slice(), &[0.0]].concat();
        weights.extend(start.iter().flat_map(|x| [x.cos(), x.sin(), x.cos(), -x.sin()]));
        let field = |w: &[f64]| descent(&examples, wave, w).iter().map(|x| scale * x).collect();
        let neuron = solution(&field, &weights, TIME, STEPS);
        (neuron, solution(&flow, start, TIME, STEPS))
    };
    let runs: Vec<_> = thread::scope(|scope| {
        let handles: Vec<_> = starts.iter().map(|start| scope.spawn(|| runs(start))).collect();
        handles.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let gap = |a: &[f64], b: &[f64]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
    let errors: Vec<f64> = runs[..RUNS]
        .iter()
        .map(|(neuron, exact)| largest(neuron.iter().zip(exact).map(|(a, b)| gap(a, b))))
        .collect();
    let mut sorted = errors.clone();
    sorted.sort_by(f64::total_cmp);
    // How far apart the solutions of the differential equation are for a start nearby, for a typical start.
    let mut typical: Vec<f64> = starts[..RUNS]
        .iter()
        .zip(&runs)
        .map(|(start, run)| {
            let near = [start[0] + APART, start[1], start[2]];
            gap(&solution(&flow, &near, TIME, STEPS)[STEPS], &run.1[STEPS]) / APART
        })
        .collect();
    typical.sort_by(f64::total_cmp);
    let path = |states: &[Vec<f64>]| gap(&states[0], &states[STEPS]);
    let growth = |k: usize| {
        let ends = [&runs[0], &runs[RUNS]].map(|run| if k == 0 { &run.0[STEPS] } else { &run.1[STEPS] });
        gap(ends[0], ends[1]) / APART
    };
    vec![
        finding(
            "neuron with 16 weights and a flow: examples",
            examples.labels.len() as f64,
            Expected::Near {
                value: 1078.0,
                within: 0.0,
            },
        ),
        finding(
            "neuron with 16 weights and a flow: factor of the loss",
            scale,
            Expected::Near {
                value: 2.22e7,
                within: 0.01e7,
            },
        ),
        finding(
            "neuron with 16 weights and a flow: largest distance from the solution, for the worst of 12 starts",
            largest(errors.iter().copied()),
            Expected::AtMost(0.026),
        ),
        finding(
            "neuron with 16 weights and a flow: the same for the sixth best of the 12 starts",
            sorted[5],
            Expected::AtMost(0.014),
        ),
        finding(
            "neuron with 16 weights and a flow: largest distance between start and end of a solution",
            largest(runs[..RUNS].iter().map(|run| path(&run.1))),
            Expected::AtLeast(20.0),
        ),
        finding(
            "neuron with 16 weights and a flow: growth of the distance of two near starts, neuron",
            growth(0),
            Expected::Near { value: 102.4, within: 2.0 },
        ),
        finding(
            "neuron with 16 weights and a flow: growth of the distance of two near starts, solutions of the equation",
            growth(1),
            Expected::Near { value: 103.0, within: 0.5 },
        ),
        finding(
            "neuron with 16 weights and a flow: the same growth for the equation, median of the 12 starts",
            (typical[5] + typical[6]) / 2.0,
            Expected::Near { value: 8.0, within: 4.0 },
        ),
    ]
}

fn run() -> Vec<Finding> {
    let mut findings = thread::scope(|scope| {
        let parts = [scope.spawn(two_labels), scope.spawn(network)];
        parts.into_iter().flat_map(|part| part.join().unwrap()).collect::<Vec<Finding>>()
    });
    findings.extend(chaos());
    findings
}
