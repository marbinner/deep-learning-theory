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
    method: "All neurons have no bias, the loss is half of the sum of the squared errors, and all weights follow gradient flow. It \
             is solved by the implicit Runge-Kutta method of Radau with three stages and order five and equal steps. First, a \
             neuron with the hyperbolic tangent has three weights. The first one is the inverse hyperbolic tangent of the \
             prediction on the test input (1, 0, 0). The second is a clock that starts at zero, and the third starts at one \
             and should stay there. The prediction should be 0.5 sin(2t) + 0.3 sin(5t) for the times from 0 to 3. The training \
             set has 20 given examples with normal inputs and the labels of a neuron with the weights 1, -1 and 0.5, and 500 \
             further examples. Their first two inputs are normal numbers with the standard deviation 1.5. The third is \
             chosen such that the product with the weights at a random point of the wanted curve is a standard normal number. \
             Their labels are the solution of a least-squares problem: the negative gradient of the loss of all examples has \
             to be near a wanted one at 300 times and, for each time, at five points: on the curve and at the distance 0.01 \
             from it in the first and in the third weight. The wanted one is that of the function minus the integral of the \
             squared velocity, plus 20 times the squared distance at a fixed clock, minus the product of this distance with \
             the velocity. There are 3000 steps. The same neuron is also trained on the 20 given examples alone. Second, a \
             network with three hidden units, the hyperbolic tangent and three weights for each unit is trained in the same \
             way until the time 2, without given examples and with 500 examples with inputs of the scale 2. The first weight of the \
             unit j = 0, 1, 2 should be 0.9 (j - 1) + 0.3 sin((3 + j) t + j). The labels are fitted to the wanted values and \
             gradients of one function near the three curves, as in the proof. They are multiplied by a million, and the loss is \
             divided by a million, so that the squares of the outputs have little effect. There are 2000 steps. Third, a neuron \
             with the activation sine plus cosine and 16 weights follows the flow of Arnold, Beltrami and Childress with the \
             factors sqrt(3), sqrt(2) and 1 in three variables. Its other weights are a clock that starts at zero and four \
             weights for each variable, which start on the surface of the proof with 80 turns. Its examples are not fitted. \
             The function whose gradient flow is wanted is minus the clock times one plus six times the squared number of \
             turns, plus 200 times the squared distance of the last 12 weights from the surface, minus the product of this \
             distance with the velocity on the surface. It is a sum of waves, of products of one weight and a wave, and of \
             squares. Products, squares and the clock are written as differences of waves with the length 0.003. Each wave \
             is made by two examples with opposite inputs, for which the sum of the squares of the outputs is constant. There \
             are five starts, the first at (0.3, 1, 2) and the others random between -pi and pi, and one more at a distance of \
             0.0001 from the first. The time is 10, with 3000 steps. The solutions of the differential equation are computed \
             with the same method and the same steps.",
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
            if largest(change.iter().copied()) < 1e-13 * (1.0 + largest(state.iter().copied())) {
                break;
            }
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

/// The width of the strip around a curve in which the function is prescribed, and the force back to the curve.
const STRIP: f64 = 0.01;
const PULL: f64 = 40.0;

/// Points in the strip around the curve with the weights `(curve, time, 1)`. The outer weight of the unit is `outer`,
/// with its derivative. For one neuron it stays at one, and the value is not used.
fn strip(curve: &[f64; 3], time: f64, outer: [f64; 2]) -> Vec<Wanted> {
    let ([x, v, a], [b, db]) = (*curve, outer);
    [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]]
        .iter()
        .map(|[o, e]| {
            let (o, e) = (o * STRIP, e * STRIP);
            Wanted {
                point: [x + o, time, 1.0 + e],
                value: 0.5 * PULL * (o * o + e * e) - db - o * v / b,
                gradient: [
                    PULL * o - v / b,
                    -1.0 / b - PULL * o * v - o * a / b + o * v * db / (b * b),
                    PULL * e,
                ],
            }
        })
        .collect()
}

/// The labels with which the sum of the labels times the values of the neuron is nearest to the negative wanted
/// function on the strips. The inputs are random. If `value` is zero only the gradients are used, and the squares of the
/// values of the neuron in the loss and the loss on the `given` examples are taken into account.
fn fitted(wanted: &[Wanted], given: Option<&Examples>, count: usize, scale: f64, value: f64, seed: u64) -> Examples {
    let mut rng = Rng::new(seed);
    let columns = (0..count).map(|_| {
        let point = wanted[(rng.uniform() * wanted.len() as f64) as usize % wanted.len()].point;
        let input = [rng.normal() * scale, rng.normal() * scale];
        [input[0], input[1], rng.normal() - input[0] * point[0] - input[1] * point[1]]
    });
    let columns: Vec<[f64; 3]> = columns.collect();
    let inputs = Matrix::from_fn(3, count, |i, m| columns[m][i]);
    let rows = if value > 0.0 { 4 } else { 3 };
    let goal = wanted.iter().flat_map(|w| {
        let mut goal = w.gradient.map(|g| -g).to_vec();
        if value > 0.0 {
            goal.push(-value * w.value);
        } else {
            for m in 0..count {
                let [z, slope] = tanh(dot(inputs.column(m), &w.point));
                add(&mut goal, z * slope, inputs.column(m));
            }
        }
        if let Some(given) = given {
            add(&mut goal[..3], -1.0, &descent(given, tanh, &w.point));
        }
        goal
    });
    let goal: Vec<f64> = goal.collect();
    let entry = |r: usize, m: usize| {
        let [z, slope] = tanh(dot(inputs.column(m), &wanted[r / rows].point));
        if r % rows < 3 { slope * inputs.at(r % rows, m) } else { value * z }
    };
    let mut matrix = Matrix::from_fn(goal.len(), count, entry);
    let sizes: Vec<f64> = (0..count).map(|m| dot(matrix.column(m), matrix.column(m)).sqrt()).collect();
    for (m, size) in sizes.iter().enumerate() {
        matrix.column_mut(m).iter_mut().for_each(|x| *x /= size);
    }
    let labels = pairs(&Factored::new(matrix, 1e-10).nearest(&goal), &sizes, |a, b| a / b);
    Examples { inputs, labels }
}

fn finding(name: &str, value: f64, expected: Expected) -> Finding {
    Finding {
        name: name.to_string(),
        value,
        expected,
    }
}

/// The function that the prediction on the test input follows, with two derivatives.
fn goal(t: f64) -> [f64; 3] {
    [
        0.5 * (2.0 * t).sin() + 0.3 * (5.0 * t).sin(),
        (2.0 * t).cos() + 1.5 * (5.0 * t).cos(),
        -2.0 * (2.0 * t).sin() - 7.5 * (5.0 * t).sin(),
    ]
}

/// The inverse of the hyperbolic tangent on a curve, with two derivatives.
fn before_tanh([h, v, a]: [f64; 3]) -> [f64; 3] {
    let s = 1.0 / (1.0 - h * h);
    [h.atanh(), v * s, a * s + 2.0 * h * v * v * s * s]
}

/// The weights of the neuron that gives the labels of the given examples.
const TEACHER: [f64; 3] = [1.0, -1.0, 0.5];

fn one_curve() -> Vec<Finding> {
    const TIME: f64 = 3.0;
    let times = (0..300).map(|i| -0.02 + (TIME + 0.04) * f64::from(i) / 299.0);
    let wanted: Vec<Wanted> = times.flat_map(|t| strip(&before_tanh(goal(t)), t, [1.0, 0.0])).collect();
    // The given examples have the labels of another neuron.
    let mut rng = Rng::new(6);
    let columns: Vec<[f64; 3]> = (0..20).map(|_| [0; 3].map(|_| rng.normal())).collect();
    let given = Examples {
        labels: columns.iter().map(|x| dot(x, &TEACHER).tanh()).collect(),
        inputs: Matrix::from_fn(3, 20, |i, m| columns[m][i]),
    };
    let further = fitted(&wanted, Some(&given), 500, 1.5, 0.0, 3);
    let start = [0.0, 0.0, 1.0];
    let both = |w: &[f64]| pairs(&descent(&given, tanh, w), &descent(&further, tanh, w), |a, b| a + b);
    let states = solution(&both, &start, TIME, 3000);
    let alone = solution(&|w| descent(&given, tanh, w), &start, TIME, 3000);
    let error = |i: usize| states[i][0].tanh() - goal(TIME * i as f64 / 3000.0)[0];
    let prediction = |i: usize| states[i][0].tanh();
    vec![
        finding(
            "neuron with 3 weights, only the 20 given examples: distance of its prediction from that of the other neuron at the end",
            (alone[3000][0].tanh() - TEACHER[0].tanh()).abs(),
            Expected::AtMost(0.05),
        ),
        finding(
            "neuron with 3 weights, 500 further examples: largest distance of its prediction from the given function",
            largest((0..=3000).map(error)),
            Expected::AtMost(0.01),
        ),
        finding(
            "neuron with 3 weights, 500 further examples: largest prediction",
            (0..=3000).map(prediction).fold(-1.0, f64::max),
            Expected::AtLeast(0.6),
        ),
        finding(
            "neuron with 3 weights, 500 further examples: smallest prediction",
            (0..=3000).map(prediction).fold(1.0, f64::min),
            Expected::AtMost(-0.6),
        ),
        finding(
            "neuron with 3 weights, 500 further examples: largest label",
            largest(further.labels.iter().copied()),
            Expected::AtLeast(1e4),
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
    let mut wanted = Vec::new();
    let mut start = vec![1.0; UNITS];
    for j in 0..UNITS {
        // The weight to the output solves b'' = (1 + v^2) / b, with one and the slope zero at the start.
        let outer = |q: &[f64]| vec![q[1], (1.0 + curve(j, q[2])[1].powi(2)) / q[0], 1.0];
        let before = solution(&|q| outer(q).iter().map(|x| -x).collect(), &[1.0, 0.0, 0.0], 0.02, 20);
        let states = solution(&outer, &before[20], TIME + 0.04, POINTS - 1);
        wanted.extend(states.iter().flat_map(|q| strip(&curve(j, q[2]), q[2], [q[0], q[1]])));
    }
    (0..UNITS).for_each(|j| start.extend([curve(j, 0.0)[0], 0.0, 1.0]));
    let rate = 1e-6;
    let mut examples = fitted(&wanted, None, 500, 2.0, 5.0, 4);
    examples.labels.iter_mut().for_each(|y| *y /= rate);
    let states = solution(&|w| network_descent(&examples, rate, w), &start, TIME, 2000);
    let errors = (0..=2000).flat_map(|i| {
        let state = &states[i];
        (0..UNITS).map(move |j| state[UNITS + 3 * j] - curve(j, TIME * i as f64 / 2000.0)[0])
    });
    vec![finding(
        "network with 3 hidden units: largest distance of the first weight of a unit from its given function",
        largest(errors),
        Expected::AtMost(0.01),
    )]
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

    fn at(&self, point: &[f64]) -> f64 {
        let value = self.0.iter().map(|(k, z)| {
            let (sin, cos) = phase(k, point).sin_cos();
            z[0] * cos - z[1] * sin
        });
        value.sum()
    }

    /// The frequencies, one of each pair of opposite ones, with the factors of the cosine and the sine.
    fn real(&self) -> impl Iterator<Item = ([i32; 4], f64, f64)> + '_ {
        let half = self.0.iter().filter(|(k, z)| **k > [0; 4] && z[0].hypot(z[1]) > 1e-13);
        half.map(|(k, z)| (*k, 2.0 * z[0], -2.0 * z[1]))
    }
}

fn phase(frequency: &[i32; 4], point: &[f64]) -> f64 {
    frequency.iter().zip(point).map(|(&k, x)| f64::from(k) * x).sum()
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

/// The training set for the activation sine plus cosine, and the start of the 12 weights that turn as waves.
fn flow_examples() -> (Examples, Vec<Waves>) {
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
    (Examples { inputs, labels }, waves)
}

fn chaos() -> Vec<Finding> {
    const TIME: f64 = 10.0;
    const STEPS: usize = 3000;
    const APART: f64 = 1e-4;
    const RUNS: usize = 5;
    let (examples, waves) = flow_examples();
    let mut rng = Rng::new(5);
    let mut starts = vec![vec![0.3, 1.0, 2.0]];
    starts.extend((1..RUNS).map(|_| (0..3).map(|_| std::f64::consts::PI * (2.0 * rng.uniform() - 1.0)).collect()));
    starts.push(vec![0.3 + APART, 1.0, 2.0]);
    let runs = |start: &Vec<f64>| {
        let mut weights = [start.as_slice(), &[0.0]].concat();
        weights.extend(waves.iter().map(|w| w.at(&weights)).collect::<Vec<f64>>());
        let neuron = solution(&|w| descent(&examples, wave, w), &weights, TIME, STEPS);
        (neuron, solution(&flow, start, TIME, STEPS))
    };
    let runs: Vec<_> = thread::scope(|scope| {
        let handles: Vec<_> = starts.iter().map(|start| scope.spawn(|| runs(start))).collect();
        handles.into_iter().map(|run| run.join().unwrap_or_default()).collect()
    });
    let gap = |a: &[f64], b: &[f64]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
    let errors: Vec<f64> = runs[..RUNS]
        .iter()
        .map(|(neuron, exact)| largest(neuron.iter().zip(exact).map(|(a, b)| gap(a, b))))
        .collect();
    let path = |states: &[Vec<f64>]| gap(&states[0], &states[STEPS]);
    let growth = |k: usize| {
        let ends = [&runs[0], &runs[RUNS]].map(|run| if k == 0 { &run.0[STEPS] } else { &run.1[STEPS] });
        gap(ends[0], ends[1]) / APART
    };
    vec![
        finding(
            "neuron with 16 weights and a flow: examples",
            examples.labels.len() as f64,
            Expected::AtMost(1200.0),
        ),
        finding(
            "neuron with 16 weights and a flow: largest label",
            largest(examples.labels.iter().copied()),
            Expected::AtLeast(1e6),
        ),
        finding(
            "neuron with 16 weights and a flow: largest distance from the solution, over 5 starts",
            largest(errors.iter().copied()),
            Expected::AtMost(0.05),
        ),
        finding(
            "neuron with 16 weights and a flow: smallest of the largest distances of the 5 starts",
            errors.iter().copied().fold(f64::INFINITY, f64::min),
            Expected::AtMost(0.01),
        ),
        finding(
            "neuron with 16 weights and a flow: largest distance between start and end of a solution",
            largest(runs[..RUNS].iter().map(|run| path(&run.1))),
            Expected::AtLeast(5.0),
        ),
        finding(
            "neuron with 16 weights and a flow: growth of the distance of two near starts, neuron",
            growth(0),
            Expected::AtLeast(2.0),
        ),
        finding(
            "neuron with 16 weights and a flow: growth of the distance of two near starts, ratio of neuron and flow",
            growth(0) / growth(1),
            Expected::Near { value: 1.0, within: 0.1 },
        ),
    ]
}

fn run() -> Vec<Finding> {
    let mut findings = thread::scope(|scope| {
        let parts = [scope.spawn(one_curve), scope.spawn(network)];
        parts
            .into_iter()
            .flat_map(|part| part.join().unwrap_or_default())
            .collect::<Vec<Finding>>()
    });
    findings.extend(chaos());
    findings
}
