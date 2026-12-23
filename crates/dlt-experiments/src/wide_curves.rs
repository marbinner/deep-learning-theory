//! Wide networks whose prediction on a test input follows chosen functions of the number of steps, with one training loss.

use std::f64::consts::PI;
use std::thread;

use dlt_figures::rng::Rng;

use crate::narrow_twin::{Factored, Matrix, dot, largest};
use crate::predictive_numbers::eigen;
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "wide-networks-with-chosen-test-curves",
    title: "Two wide networks with the same inputs, the same start and the same training loss have different chosen test curves",
    method: "A network with one hidden layer of ReLU units and three inputs has no bias. The hidden weights start as standard \
             normal numbers, and the weights to the output as normal numbers with the variance 0.01 divided by the width. The 40 \
             inputs are eight random points of the unit sphere, each turned about the third axis by the multiples of 72 degrees. \
             The test input is (1, 0, 0). All weights are trained by 10,000 steps of gradient descent on half of the mean squared \
             error, with the learning rate 8 divided by the width. The prediction on the test input, minus its value at the start, \
             should follow two functions of the number of steps k. With L, the decimal logarithm of k, and s(z), the logistic \
             function of 4z, the first is 0.8 s(L - 8/7) - 0.6 s(L - 15.2/7) + 0.7 s(L - 3.2), and the second is 0.9 s(L - 3.2). \
             The labels are computed from the limit of infinite width, in which gradient descent is linear in the labels with the \
             kernel E relu(w.x) relu(w.x'), which has a closed form. The rotation makes pairs of equal eigenvalues of this kernel \
             on the inputs. For each pair the test input depends on one direction of the plane of its eigenvectors only. The \
             components of the labels in these directions are found by least squares at 200 numbers of steps from 1 to 10,000 with \
             equal ratios before rounding, with the squares of the components, for labels divided by the square root of 40, times \
             9e-6 added to the mean of the squared errors. The components in the other direction of each plane are chosen such \
             that both label sets have the same length in each plane, which is the larger one of the two found lengths. So in the \
             limit both training losses are the same at each step. The networks have 10,000 hidden units and two random starts, \
             and 1000 units and one start.",
    file: file!(),
    run,
};

/// The steps, the learning rate times the width, and the number of turns in a full circle.
const STEPS: usize = 10_000;
const RATE: f64 = 8.0;
const TURNS: usize = 5;
const TEST: [f64; 3] = [1.0, 0.0, 0.0];

/// The mean of the product of two outputs of a random ReLU unit.
fn kernel(a: &[f64], b: &[f64]) -> f64 {
    let sizes = (dot(a, a) * dot(b, b)).sqrt();
    let cos = (dot(a, b) / sizes).clamp(-1.0, 1.0);
    let angle = cos.acos();
    sizes / (2.0 * PI) * (angle.sin() + (PI - angle) * cos)
}

/// The two functions of the number of steps.
fn goal(which: usize, step: usize) -> f64 {
    let place = (step as f64).log10();
    let rise = |middle: f64| 1.0 / (1.0 + (4.0 * (middle - place)).exp());
    match (step, which) {
        (0, _) => 0.0,
        (_, 0) => 0.8 * rise(8.0 / 7.0) - 0.6 * rise(15.2 / 7.0) + 0.7 * rise(3.2),
        _ => 0.9 * rise(3.2),
    }
}

/// A plane of eigenvectors with one eigenvalue: the eigenvalue, the size of the part that the test input depends on, the
/// direction of this part and the direction orthogonal to it.
struct Plane {
    value: f64,
    size: f64,
    seen: Vec<f64>,
    unseen: Vec<f64>,
}

fn planes(inputs: &[[f64; 3]]) -> Vec<Plane> {
    let count = inputs.len() as f64;
    let matrix = inputs.iter().map(|a| inputs.iter().map(|b| kernel(a, b) / count).collect());
    let (values, vectors) = eigen(matrix.collect());
    let test: Vec<f64> = inputs.iter().map(|x| kernel(&TEST, x) / count.sqrt()).collect();
    let mut order: Vec<usize> = (0..inputs.len()).collect();
    order.sort_by(|&a, &b| values[b].total_cmp(&values[a]));
    let same = |a: usize, b: usize| (values[order[a]] - values[order[b]]).abs() < 1e-10;
    let mut result = Vec::new();
    let mut at = 0;
    while at < order.len() {
        let end = (at + 1..order.len()).find(|&k| !same(k, at)).unwrap_or(order.len());
        if end - at == 2 {
            let pair = [&vectors[order[at]], &vectors[order[at + 1]]];
            let parts = pair.map(|v| dot(v, &test));
            let size = parts[0].hypot(parts[1]);
            let mixed = |a: f64, b: f64| (0..test.len()).map(|i| (a * pair[0][i] + b * pair[1][i]) / size).collect();
            result.push(Plane {
                value: values[order[at]],
                size,
                seen: mixed(parts[0], parts[1]),
                unseen: mixed(-parts[1], parts[0]),
            });
        }
        at = end;
    }
    result
}

/// The two label sets, with the predictions and the losses of the limit of infinite width at the given steps.
struct Design {
    labels: [Vec<f64>; 2],
    predictions: [Vec<f64>; 2],
    losses: Vec<f64>,
}

fn design(planes: &[Plane], steps: &[usize]) -> Design {
    let left = |plane: &Plane, step: usize| (1.0 - RATE * plane.value).powi(step as i32);
    let moved = |step: usize, m: usize| (1.0 - left(&planes[m], step)) / planes[m].value * planes[m].size;
    let mean = (steps.len() as f64).sqrt();
    let matrix = Matrix::from_fn(steps.len() + planes.len(), planes.len(), |r, m| match r.checked_sub(steps.len()) {
        None => moved(steps[r], m) / mean,
        Some(at) => 3e-3 * f64::from(u8::from(at == m)),
    });
    let factored = Factored::new(matrix, 1e-12);
    let found = [0, 1].map(|which| {
        let mut wanted: Vec<f64> = steps.iter().map(|&k| goal(which, k) / mean).collect();
        wanted.resize(steps.len() + planes.len(), 0.0);
        factored.nearest(&wanted)
    });
    let sizes: Vec<f64> = found[0].iter().zip(&found[1]).map(|(a, b)| a.abs().max(b.abs())).collect();
    let count = planes[0].seen.len();
    let labels = found.each_ref().map(|part| {
        let mut labels = vec![0.0; count];
        for ((plane, part), size) in planes.iter().zip(part).zip(&sizes) {
            let other = (size * size - part * part).sqrt();
            for (i, label) in labels.iter_mut().enumerate() {
                *label += (count as f64).sqrt() * (part * plane.seen[i] + other * plane.unseen[i]);
            }
        }
        labels
    });
    let predictions = found.each_ref().map(|part| {
        let at = |&k: &usize| part.iter().enumerate().map(|(m, c)| c * moved(k, m)).sum();
        steps.iter().map(at).collect()
    });
    let loss = |&k: &usize| planes.iter().zip(&sizes).map(|(p, s)| (s * left(p, k)).powi(2)).sum();
    Design {
        labels,
        predictions,
        losses: steps.iter().map(loss).collect(),
    }
}

/// The hidden weights, one list for each input, and the weights to the output.
#[derive(Clone)]
struct Network {
    hidden: [Vec<f64>; 3],
    outer: Vec<f64>,
}

/// The units that are computed together.
const BLOCK: usize = 500;

impl Network {
    fn new(width: usize, seed: u64) -> Network {
        let mut rng = Rng::new(seed);
        let hidden = [0; 3].map(|_| (0..width).map(|_| rng.normal()).collect());
        let outer = (0..width).map(|_| 0.01 * rng.normal() / (width as f64).sqrt()).collect();
        Network { hidden, outer }
    }

    /// The outputs for all inputs. The sums over the units have eight parts, which the processor adds at the same time.
    fn outputs(&self, inputs: &[[f64; 3]]) -> Vec<f64> {
        const PARTS: usize = 8;
        let [u, v, w] = self.hidden.each_ref().map(|part| part.chunks_exact(PARTS));
        let mut sums = vec![[0.0; PARTS]; inputs.len()];
        for (((u, v), w), a) in u.zip(v).zip(w).zip(self.outer.chunks_exact(PARTS)) {
            for ([x, y, z], sums) in inputs.iter().zip(&mut sums) {
                for j in 0..PARTS {
                    sums[j] += a[j] * (x * u[j] + y * v[j] + z * w[j]).max(0.0);
                }
            }
        }
        sums.iter().map(|parts| parts.iter().sum()).collect()
    }

    /// One step of gradient descent. The rate is the learning rate divided by the number of examples.
    fn step(&mut self, inputs: &[[f64; 3]], errors: &[f64], rate: f64) {
        let width = self.outer.len();
        for from in (0..width).step_by(BLOCK) {
            let range = from..(from + BLOCK).min(width);
            let [u, v, w] = self.hidden.each_mut().map(|part| &mut part[range.clone()]);
            let outer = &mut self.outer[range];
            let mut change = [[0.0; BLOCK]; 4];
            let [cu, cv, cw, ca] = &mut change;
            for (input, error) in inputs.iter().zip(errors) {
                let [x, y, z] = *input;
                for j in 0..outer.len() {
                    let sum = x * u[j] + y * v[j] + z * w[j];
                    let on = if sum > 0.0 { *error } else { 0.0 };
                    cu[j] += on * x;
                    cv[j] += on * y;
                    cw[j] += on * z;
                    ca[j] += on * sum;
                }
            }
            for j in 0..outer.len() {
                let a = rate * outer[j];
                outer[j] -= rate * ca[j];
                u[j] -= a * cu[j];
                v[j] -= a * cv[j];
                w[j] -= a * cw[j];
            }
        }
    }
}

/// The change of the prediction on the test input and the mean squared error at the given steps.
fn trained(mut network: Network, inputs: &[[f64; 3]], labels: &[f64], steps: &[usize]) -> Vec<[f64; 2]> {
    let count = inputs.len() as f64;
    let rate = RATE / network.outer.len() as f64 / count;
    let test = |network: &Network| network.outputs(&[TEST])[0];
    let start = test(&network);
    let mut result = Vec::new();
    for step in 0..=STEPS {
        let errors: Vec<f64> = network.outputs(inputs).iter().zip(labels).map(|(output, y)| output - y).collect();
        if steps.contains(&step) {
            result.push([test(&network) - start, dot(&errors, &errors) / count]);
        }
        network.step(inputs, &errors, rate);
    }
    result
}

fn finding(name: &str, value: f64, expected: Expected) -> Finding {
    Finding {
        name: name.to_string(),
        value,
        expected,
    }
}

fn run() -> Vec<Finding> {
    let mut rng = Rng::new(21);
    let points: Vec<[f64; 3]> = (0..8)
        .map(|_| {
            let point = [0; 3].map(|_| rng.normal());
            let size = dot(&point, &point).sqrt();
            point.map(|x| x / size)
        })
        .collect();
    let turned = |[x, y, z]: [f64; 3], k: usize| {
        let (sin, cos) = (2.0 * PI * k as f64 / TURNS as f64).sin_cos();
        [cos * x - sin * y, sin * x + cos * y, z]
    };
    let inputs: Vec<[f64; 3]> = points.iter().flat_map(|&p| (0..TURNS).map(move |k| turned(p, k))).collect();
    let mut steps: Vec<usize> = (0..200).map(|i| (STEPS as f64).powf(f64::from(i) / 199.0).round() as usize).collect();
    steps.dedup();
    steps.insert(0, 0);
    let planes = planes(&inputs);
    let design = design(&planes, &steps);
    let runs: Vec<Vec<[f64; 2]>> = thread::scope(|scope| {
        let kinds = [(10_000, 1), (10_000, 2), (1000, 3)].into_iter().flat_map(|(width, seed)| [(width, seed, 0), (width, seed, 1)]);
        let (inputs, steps, design) = (&inputs, &steps, &design);
        let handles: Vec<_> = kinds
            .map(|(width, seed, which)| scope.spawn(move || trained(Network::new(width, seed), inputs, &design.labels[which], steps)))
            .collect();
        handles.into_iter().map(|run| run.join().unwrap()).collect()
    });
    let far = |values: &dyn Fn(usize) -> f64, which: usize| largest((0..steps.len()).map(|i| values(i) - goal(which, steps[i])));
    let limit = |which: usize| far(&|i| design.predictions[which][i], which);
    let network = |run: usize| far(&|i| runs[run][i][0], run % 2);
    let apart = |a: usize| largest((0..steps.len()).map(|i| runs[a][i][1] - runs[a + 1][i][1])) / design.losses[0];
    for i in 0..=20 {
        let at = steps.iter().position(|&k| k as f64 >= 10f64.powf(0.2 * i as f64) - 0.51).unwrap();
        println!("{} {:.3} {:.3} {:.4} | {:.3} {:.3} {:.4}", steps[at], runs[0][at][0], runs[1][at][0], runs[0][at][1] / design.losses[0], design.predictions[0][at], design.predictions[1][at], design.losses[at]/design.losses[0]);
    }
    vec![
        finding("planes", planes.len() as f64, Expected::AtLeast(0.0)),
        finding("rms", design.losses[0].sqrt(), Expected::AtLeast(0.0)),
        finding("largest label", largest(design.labels.iter().flatten().copied()), Expected::AtLeast(0.0)),
        finding("limit 0", limit(0), Expected::AtLeast(0.0)),
        finding("limit 1", limit(1), Expected::AtLeast(0.0)),
        finding("net 1e4 a 0", network(0), Expected::AtLeast(0.0)),
        finding("net 1e4 a 1", network(1), Expected::AtLeast(0.0)),
        finding("net 1e4 b 0", network(2), Expected::AtLeast(0.0)),
        finding("net 1e4 b 1", network(3), Expected::AtLeast(0.0)),
        finding("net 1e3 0", network(4), Expected::AtLeast(0.0)),
        finding("net 1e3 1", network(5), Expected::AtLeast(0.0)),
        finding("loss apart", apart(0), Expected::AtLeast(0.0)),
        finding("loss apart", apart(2), Expected::AtLeast(0.0)),
        finding("loss apart 1e3", apart(4), Expected::AtLeast(0.0)),
    ]
}
