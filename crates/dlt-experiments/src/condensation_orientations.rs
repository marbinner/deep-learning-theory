//! How many orientations the input weights of a two-layer network condense onto, from a small
//! initialization, when the activation has multiplicity three and the input has three entries:
//! eight, where the conjecture of Zhou et al. (2021) allows twice the multiplicity, six.
//!
//! At leading order the orientation of a unit's input weight follows the gradient flow, on the
//! unit sphere, of the form of degree three that the data define, upward or downward by the sign
//! of the unit's output weight. On four inputs at the corners of a regular tetrahedron, with equal
//! labels, that form is a multiple of the product of the three coordinates: it has four maxima,
//! the corners, and four minima, their opposites. The experiment trains the network itself, with
//! its activation and its residuals, by Adam as the source's experiments do, and counts the
//! orientations that its units reach.

use crate::{Expected, Experiment, Finding};
use dlt_figures::rng::Rng;

pub static EXPERIMENT: Experiment = Experiment {
    id: "condensation-orientations",
    title: "Orientations onto which a two-layer network with the activation *x*² tanh *x* condenses from a small initialization",
    method: "A network with one hidden layer of 200 units and no biases, f(x) = the sum over the units of \
             a φ(w · x), with φ(z) = z² tanh z, whose multiplicity is three. The training set is the four \
             corners (1, 1, 1), (1, −1, −1), (−1, 1, −1), (−1, −1, 1) of a regular tetrahedron, divided by \
             the square root of 3, each with the label 1. Every output weight *a* and every entry of every \
             input weight *w* is drawn from a normal distribution of mean 0 and standard deviation 0.001. The \
             loss is half the mean of the squared residuals over the training set, and the network is \
             trained by Adam on the whole training set, with the learning rate 0.00001, the decay rates 0.9 \
             and 0.999 of the two moments, corrected for their bias, and 10^-15 added to the root of the \
             second moment. Training stops at the end of the initial stage, when an output first reaches 0.1 \
             in absolute value. Each unit's orientation is then the unit vector u = w/‖w‖. The units are \
             taken in order, each joins the first group whose first unit has an orientation with cosine at \
             least 0.99 with its own, and otherwise starts a group; the orientations reached are the groups \
             that hold at least 2 per cent of the units. They are compared with the orientations of the \
             statement, the four corners and their opposites, and the share of the units within cosine 0.99 \
             of one of these eight is measured. The whole is run three times, with the seeds 7, 1 and 2 of \
             the random draws.",
    file: file!(),
    run,
};

const WIDTH: usize = 200;
const SCALE: f64 = 0.001;
/// The seeds of the three runs.
const SEEDS: [u64; 3] = [7, 1, 2];
/// The learning rate of Adam, a hundredth of the scale of the initialization.
const RATE: f64 = 0.00001;
const MOMENTUM: f64 = 0.9;
const SQUARES: f64 = 0.999;
const EPSILON: f64 = 1e-15;
/// The initial stage ends when an output reaches this size.
const END: f64 = 0.1;
const SAME: f64 = 0.99;
const SHARE: f64 = 0.02;

fn activation(z: f64) -> f64 {
    z * z * z.tanh()
}

fn derivative(z: f64) -> f64 {
    let t = z.tanh();
    2.0 * z * t + z * z * (1.0 - t * t)
}

/// The input weights of the units at the end of the initial stage.
fn train(inputs: &[Vec<f64>], labels: &[f64], seed: u64) -> Vec<Vec<f64>> {
    let dimension = inputs[0].len();
    let n = inputs.len() as f64;
    let mut rng = Rng::new(seed);
    // Each unit's parameters: its output weight, then its input weight.
    let mut theta: Vec<Vec<f64>> = (0..WIDTH)
        .map(|_| (0..=dimension).map(|_| SCALE * rng.normal()).collect())
        .collect();
    let mut first = vec![vec![0.0; dimension + 1]; WIDTH];
    let mut second = vec![vec![0.0; dimension + 1]; WIDTH];
    let mut pre = vec![vec![0.0; inputs.len()]; WIDTH];
    let mut steps: i32 = 0;
    while steps < 1_000_000 {
        for (k, unit) in theta.iter().enumerate() {
            for (i, x) in inputs.iter().enumerate() {
                pre[k][i] = unit[1..].iter().zip(x).map(|(a, b)| a * b).sum();
            }
        }
        let outputs: Vec<f64> = (0..inputs.len())
            .map(|i| (0..WIDTH).map(|k| theta[k][0] * activation(pre[k][i])).sum::<f64>())
            .collect();
        if outputs.iter().any(|f| f.abs() >= END) {
            break;
        }
        steps += 1;
        for k in 0..WIDTH {
            let mut gradient = vec![0.0; dimension + 1];
            for (i, x) in inputs.iter().enumerate() {
                let residual = (outputs[i] - labels[i]) / n;
                gradient[0] += residual * activation(pre[k][i]);
                let scale = residual * theta[k][0] * derivative(pre[k][i]);
                for (g, value) in gradient[1..].iter_mut().zip(x) {
                    *g += scale * value;
                }
            }
            for (j, g) in gradient.into_iter().enumerate() {
                first[k][j] = MOMENTUM * first[k][j] + (1.0 - MOMENTUM) * g;
                second[k][j] = SQUARES * second[k][j] + (1.0 - SQUARES) * g * g;
                let m = first[k][j] / (1.0 - MOMENTUM.powi(steps));
                let v = second[k][j] / (1.0 - SQUARES.powi(steps));
                theta[k][j] -= RATE * m / (v.sqrt() + EPSILON);
            }
        }
    }
    theta.into_iter().map(|unit| unit[1..].to_vec()).collect()
}

/// The orientations reached, each with its share of the units, and the share of the units
/// within cosine `SAME` of one of the expected orientations.
fn orientations(weights: &[Vec<f64>], expected: &[Vec<f64>]) -> (Vec<f64>, f64) {
    let units: Vec<Vec<f64>> = weights
        .iter()
        .map(|w| {
            let norm = w.iter().map(|v| v * v).sum::<f64>().sqrt();
            w.iter().map(|v| v / norm).collect()
        })
        .collect();
    let cosine = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let mut groups: Vec<(Vec<f64>, usize)> = Vec::new();
    let mut near = 0;
    for u in &units {
        match groups.iter_mut().find(|group| cosine(&group.0, u) >= SAME) {
            Some(group) => group.1 += 1,
            None => groups.push((u.clone(), 1)),
        }
        if expected.iter().any(|e| cosine(e, u) >= SAME) {
            near += 1;
        }
    }
    let total = units.len() as f64;
    let shares = groups
        .iter()
        .map(|group| group.1 as f64 / total)
        .filter(|share| *share >= SHARE)
        .collect();
    (shares, near as f64 / total)
}

fn tetrahedron() -> Vec<Vec<f64>> {
    let r = 3f64.sqrt();
    vec![
        vec![1.0 / r, 1.0 / r, 1.0 / r],
        vec![1.0 / r, -1.0 / r, -1.0 / r],
        vec![-1.0 / r, 1.0 / r, -1.0 / r],
        vec![-1.0 / r, -1.0 / r, 1.0 / r],
    ]
}

/// The points and their opposites.
fn with_opposites(points: &[Vec<f64>]) -> Vec<Vec<f64>> {
    points.iter().flat_map(|p| [p.clone(), p.iter().map(|v| -v).collect()]).collect()
}

fn run() -> Vec<Finding> {
    let inputs = tetrahedron();
    let labels = vec![1.0; inputs.len()];
    let expected = with_opposites(&inputs);
    let mut findings = Vec::new();
    let mut nearest: f64 = 1.0;
    for seed in SEEDS {
        let (shares, near) = orientations(&train(&inputs, &labels, seed), &expected);
        findings.push(Finding {
            name: format!("orientations reached, each by at least 2 per cent of the units, with seed {seed}"),
            value: shares.len() as f64,
            expected: Expected::Near { value: 8.0, within: 0.0 },
        });
        nearest = nearest.min(near);
    }
    findings.push(Finding {
        name: "smallest share, over the three runs, of the units within cosine 0.99 of a corner of the tetrahedron or its opposite"
            .to_string(),
        value: nearest,
        expected: Expected::AtLeast(0.95),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_network_condenses_onto_more_orientations_than_twice_the_multiplicity() {
        for finding in run() {
            assert!(finding.holds(), "{}: {}", finding.name, finding.value);
        }
    }

    #[test]
    fn the_corners_of_the_tetrahedron_are_unit_vectors_that_sum_to_zero() {
        let corners = tetrahedron();
        for corner in &corners {
            assert!((corner.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-12);
        }
        for i in 0..3 {
            assert!(corners.iter().map(|corner| corner[i]).sum::<f64>().abs() < 1e-12);
        }
        assert_eq!(with_opposites(&corners).len(), 8);
    }
}
