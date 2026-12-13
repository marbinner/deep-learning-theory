//! Gradient descent at the edge of stability on the small tanh network of the figure
//! `edge-of-stability-sharpness`, against the constrained trajectory of Damian, Nichani and Lee
//! (projected gradient descent on the set where the sharpness is at most `2 / η`) and against
//! gradient flow, all three started where gradient descent first becomes unstable.

use dlt_figures::edge_of_stability::{Task, start};

use crate::{Expected, Experiment, Finding};

/// The starts of the network that are trained, as seeds of the figure's initialization.
const SEEDS: [u64; 4] = [0, 1, 2, 3];
/// The learning rates.
const RATES: [f64; 2] = [0.2, 0.25];
/// How long the three trajectories are followed after the start of the instability, in units
/// of training time: the learning rate times the number of steps.
const SPAN: f64 = 300.0;
/// How often the distances and the sharpness are measured, in the same units.
const EVERY: f64 = 2.0;
/// The longest that gradient descent may take to become unstable, in the same units.
const ONSET: f64 = 400.0;
/// The step of the Runge-Kutta integration of gradient flow.
const FLOW_STEP: f64 = 0.05;
/// The rounds of power iteration, from the eigenvector found the step before, for each
/// sharpness on the constrained trajectory.
const ROUNDS: usize = 4;
/// The half-width of the central difference that gives the gradient of the sharpness.
const DIFFERENCE: f64 = 1e-4;

pub static EXPERIMENT: Experiment = Experiment {
    id: "edge-of-stability-constrained-trajectory",
    title: "Gradient descent at the edge of stability on a small tanh network, against the constrained trajectory and gradient flow",
    method: "The network and the data are those of the figure on the sharpness at the edge of stability: \
             one hidden layer of 16 tanh units, one input and one output, fit by half the mean squared error \
             to the Chebyshev polynomial 8*x*⁴ − 8*x*² + 1 at 12 equally spaced inputs from −1 to 1, from the \
             initializations of seeds 0 to 3 (standard normal hidden weights and biases, output weights with \
             variance 1/16, output bias zero). The sharpness is the eigenvalue of the Hessian of the training \
             loss that is largest in absolute value, by power iteration with exact products of the Hessian and \
             a vector. For each learning rate *η* = 0.2 and 0.25, full-batch gradient descent runs until the \
             sharpness first reaches 2/*η* (a start whose sharpness is above 2/*η* from the outset is left \
             out: seed 1 at *η* = 0.25). From that point three trajectories are followed for 300 units of \
             training time, the learning rate times the number of steps. (1) Gradient descent itself. \
             (2) Gradient flow, integrated by the classical Runge-Kutta method with step 0.05. (3) The \
             constrained trajectory of Damian, Nichani and Lee: projected gradient descent with the same \
             learning rate onto the set where the sharpness is at most 2/*η* and the gradient has no \
             component along the top eigenvector *u*. As in their Appendix D, the projection is linearized: \
             after each gradient step come three rounds of correction, each a Newton step along *u* that sets \
             the gradient's component along *u* to zero and then, if the sharpness is above 2/*η*, a step \
             along the gradient of the sharpness that brings it to 2/*η* to first order. The gradient of the \
             sharpness is the third derivative of the loss along *u* twice, from a central difference of \
             Hessian-vector products with half-width 10⁻⁴. Every 2 units of time are measured: the distance \
             from gradient descent, the mean of its last two iterates (which removes its oscillation of \
             period two), to the constrained trajectory; the distance from gradient descent to gradient flow; \
             the sharpness at the mean of the last two iterates, as a share of 2/*η*; and the second \
             eigenvalue of the Hessian on the constrained trajectory, by power iteration with *u* removed. \
             A cycle ends where the sharpness of gradient descent falls from above 2/*η* to below it. The \
             findings, for each learning rate over the starts: the lowest peak sharpness of the first cycle; \
             the smallest, over the starts, of the largest distance to the constrained trajectory over the \
             span divided by the distance to gradient flow at its end; the largest, over the starts, of the \
             least distance to the constrained trajectory after the first cycle divided by the distance to \
             gradient flow at the same time; for the starts with two completed cycles, the largest ratio of \
             the overshoot of the second cycle (its peak sharpness over 2/*η*, minus one) to that of the \
             first; and the largest second eigenvalue on the constrained trajectory, as a share of 2/*η*.",
    file: file!(),
    run,
};

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

fn distance(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt()
}

/// The second eigenvalue of the Hessian, largest in absolute value once `first` is removed.
fn second(task: &Task, theta: &[f64], first: &[f64], vector: &mut [f64], rounds: usize) -> f64 {
    let mut image = vec![0.0; vector.len()];
    let mut value = 0.0;
    for _ in 0..rounds {
        let along = dot(vector, first);
        for (entry, f) in vector.iter_mut().zip(first) {
            *entry -= along * f;
        }
        let length = norm(vector);
        for entry in vector.iter_mut() {
            *entry /= length;
        }
        task.hessian_times(theta, vector, &mut image);
        let along = dot(&image, first);
        for (entry, f) in image.iter_mut().zip(first) {
            *entry -= along * f;
        }
        value = dot(vector, &image);
        let length = norm(&image);
        for (entry, a) in vector.iter_mut().zip(&image) {
            *entry = a / length;
        }
    }
    value
}

/// The gradient of the sharpness: the third derivative of the loss along `u` twice, as the
/// central difference of the products of the Hessian with `u` along `u`.
fn sharpness_gradient(task: &Task, theta: &[f64], u: &[f64], out: &mut [f64]) {
    let plus: Vec<f64> = theta.iter().zip(u).map(|(t, v)| t + DIFFERENCE * v).collect();
    let minus: Vec<f64> = theta.iter().zip(u).map(|(t, v)| t - DIFFERENCE * v).collect();
    let mut high = vec![0.0; theta.len()];
    task.hessian_times(&plus, u, &mut high);
    task.hessian_times(&minus, u, out);
    for (entry, h) in out.iter_mut().zip(&high) {
        *entry = (h - *entry) / (2.0 * DIFFERENCE);
    }
}

/// Three rounds of correction onto the stable set: a Newton step along the top eigenvector `u`
/// that sets the gradient's component along it to zero, then, if the sharpness is above
/// `2 / rate`, a linearized step along the gradient of the sharpness that brings it there.
fn correct(task: &Task, theta: &mut [f64], u: &mut [f64], rate: f64) {
    let size = theta.len();
    let mut gradient = vec![0.0; size];
    let mut slope = vec![0.0; size];
    for _ in 0..3 {
        let sharpness = task.sharpness(theta, u, ROUNDS);
        task.loss(theta, &mut gradient);
        let along = dot(&gradient, u);
        for (entry, v) in theta.iter_mut().zip(u.iter()) {
            *entry -= along / sharpness * v;
        }
        let sharpness = task.sharpness(theta, u, ROUNDS);
        if sharpness > 2.0 / rate {
            sharpness_gradient(task, theta, u, &mut slope);
            let step = (sharpness - 2.0 / rate) / dot(&slope, &slope);
            for (entry, s) in theta.iter_mut().zip(&slope) {
                *entry -= step * s;
            }
        }
    }
}

/// Gradient flow over `time` by the classical Runge-Kutta method.
fn flow(task: &Task, theta: &mut [f64], time: f64) {
    let steps = (time / FLOW_STEP).round() as usize;
    if steps == 0 {
        return;
    }
    let size = theta.len();
    let h = time / steps as f64;
    let mut k = [vec![0.0; size], vec![0.0; size], vec![0.0; size], vec![0.0; size]];
    let mut point = vec![0.0; size];
    for _ in 0..steps {
        task.loss(theta, &mut k[0]);
        for stage in 1..4 {
            let scale = if stage == 3 { h } else { h / 2.0 };
            for i in 0..size {
                point[i] = theta[i] - scale * k[stage - 1][i];
            }
            let (_, rest) = k.split_at_mut(stage);
            task.loss(&point, &mut rest[0]);
        }
        for i in 0..size {
            theta[i] -= h / 6.0 * (k[0][i] + 2.0 * k[1][i] + 2.0 * k[2][i] + k[3][i]);
        }
    }
}

/// The three trajectories measured at one time.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// The distance from gradient descent, the mean of its last two iterates, to the
    /// constrained trajectory.
    pub to_constrained: f64,
    /// The distance from gradient descent to gradient flow.
    pub to_flow: f64,
    /// The sharpness at the mean of the last two iterates of gradient descent, times the rate
    /// over 2: above 1 when it is above the threshold.
    pub sharpness: f64,
    /// The second eigenvalue of the Hessian on the constrained trajectory, times the rate over 2.
    pub second: f64,
}

/// What one start and one learning rate give: the three trajectories every `EVERY` units of
/// training time after the start of the instability.
pub struct Tracked {
    pub points: Vec<Point>,
}

impl Tracked {
    /// The stretches between the times at which the sharpness of gradient descent falls from
    /// above the threshold to below it: one cycle of the instability each.
    fn cycles(&self) -> Vec<&[Point]> {
        let mut cycles = Vec::new();
        let mut begin = 0;
        for i in 1..self.points.len() {
            if self.points[i - 1].sharpness >= 1.0 && self.points[i].sharpness < 1.0 {
                cycles.push(&self.points[begin..i]);
                begin = i;
            }
        }
        cycles
    }

    /// The highest sharpness of each completed cycle, as a share of the threshold.
    pub fn peaks(&self) -> Vec<f64> {
        self.cycles()
            .iter()
            .map(|cycle| cycle.iter().map(|p| p.sharpness).fold(0.0, f64::max))
            .collect()
    }

    /// The largest distance to the constrained trajectory over the span, as a share of the
    /// distance to gradient flow at its end.
    pub fn farthest(&self) -> f64 {
        let end = self.points.last().map_or(f64::NAN, |p| p.to_flow);
        self.points.iter().map(|p| p.to_constrained).fold(0.0, f64::max) / end
    }

    /// The least distance to the constrained trajectory, as a share of the distance to gradient
    /// flow at the same time, after the first cycle.
    pub fn closest(&self) -> Option<f64> {
        let first = self.cycles().first()?.len();
        self.points[first..].iter().map(|p| p.to_constrained / p.to_flow).reduce(f64::min)
    }
}

pub fn track(seed: u64, rate: f64) -> Option<Tracked> {
    let (task, mut theta) = start(seed);
    let size = theta.len();
    let mut gradient = vec![0.0; size];
    let mut u: Vec<f64> = (0..size).map(|i| ((i * 7 + 3) % 11) as f64 - 5.0).collect();
    let mut sharpness = task.sharpness(&theta, &mut u, 60);
    if sharpness >= 2.0 / rate {
        // Unstable from the start: there is no stretch of stable training before the edge.
        return None;
    }
    let mut step = 0;
    while sharpness < 2.0 / rate {
        if step as f64 * rate > ONSET {
            return None;
        }
        task.loss(&theta, &mut gradient);
        for (entry, g) in theta.iter_mut().zip(&gradient) {
            *entry -= rate * g;
        }
        step += 1;
        sharpness = task.sharpness(&theta, &mut u, 5);
    }
    let mut descent = theta.clone();
    let mut previous = theta.clone();
    let mut constrained = theta.clone();
    let mut flowing = theta;
    let mut v = u.clone();
    correct(&task, &mut constrained, &mut v, rate);
    let mut w: Vec<f64> = (0..size).map(|i| ((i * 5 + 1) % 13) as f64 - 6.0).collect();
    let mut x = u;
    let steps = (SPAN / rate).round() as usize;
    let every = (EVERY / rate).round() as usize;
    let mut points = Vec::new();
    for k in 1..=steps {
        previous.copy_from_slice(&descent);
        task.loss(&descent, &mut gradient);
        for (entry, g) in descent.iter_mut().zip(&gradient) {
            *entry -= rate * g;
        }
        task.loss(&constrained, &mut gradient);
        for (entry, g) in constrained.iter_mut().zip(&gradient) {
            *entry -= rate * g;
        }
        correct(&task, &mut constrained, &mut v, rate);
        if k % every == 0 {
            flow(&task, &mut flowing, every as f64 * rate);
            let mean: Vec<f64> = descent.iter().zip(&previous).map(|(a, b)| (a + b) / 2.0).collect();
            points.push(Point {
                to_constrained: distance(&mean, &constrained),
                to_flow: distance(&descent, &flowing),
                sharpness: task.sharpness(&mean, &mut x, 20) * rate / 2.0,
                second: second(&task, &constrained, &v, &mut w, 30).abs() * rate / 2.0,
            });
        }
    }
    Some(Tracked { points })
}

/// What the findings compare with: the statement's bounds.
const OVERSHOOT: f64 = 1.05;
const DEPARTURE: f64 = 0.25;
const RETURN: f64 = 0.1;
const DAMPING: f64 = 0.9;
/// The second eigenvalue may not come near the threshold: the theory has one unstable direction.
const SECOND: f64 = 0.95;

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    for &rate in &RATES {
        let tracked: Vec<Tracked> = SEEDS.iter().filter_map(|&seed| track(seed, rate)).collect();
        let starts = tracked.len();
        let lowest = |values: Vec<f64>| values.into_iter().fold(f64::INFINITY, f64::min);
        let highest = |values: Vec<f64>| values.into_iter().fold(f64::NEG_INFINITY, f64::max);
        findings.push(Finding {
            name: format!("*η* = {rate}, {starts} starts: lowest peak sharpness of the first cycle, over 2/*η*"),
            value: lowest(tracked.iter().map(|t| t.peaks().first().copied().unwrap_or(f64::NAN)).collect()),
            expected: Expected::AtLeast(OVERSHOOT),
        });
        findings.push(Finding {
            name: format!(
                "*η* = {rate}, {starts} starts: smallest largest distance to the constrained trajectory, over the final distance to gradient flow"
            ),
            value: lowest(tracked.iter().map(Tracked::farthest).collect()),
            expected: Expected::AtLeast(DEPARTURE),
        });
        findings.push(Finding {
            name: format!(
                "*η* = {rate}, {starts} starts: largest closest approach to the constrained trajectory after the first cycle, over the distance to gradient flow"
            ),
            value: highest(tracked.iter().map(|t| t.closest().unwrap_or(f64::NAN)).collect()),
            expected: Expected::AtMost(RETURN),
        });
        let damped: Vec<f64> = tracked
            .iter()
            .filter_map(|t| match t.peaks()[..] {
                [first, second, ..] => Some((second - 1.0) / (first - 1.0)),
                _ => None,
            })
            .collect();
        findings.push(Finding {
            name: format!(
                "*η* = {rate}, {} starts with two cycles: largest overshoot of the second cycle, over that of the first",
                damped.len()
            ),
            value: highest(damped),
            expected: Expected::AtMost(DAMPING),
        });
        findings.push(Finding {
            name: format!(
                "*η* = {rate}, {starts} starts: largest second eigenvalue of the Hessian on the constrained trajectory, over 2/*η*"
            ),
            value: highest(tracked.iter().flat_map(|t| t.points.iter().map(|p| p.second)).collect()),
            expected: Expected::AtMost(SECOND),
        });
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_start_gives_its_numbers() {
        // A start that gave no cycle or no closest approach would make a finding not a number,
        // which fails it: the span covers at least one cycle of every start.
        for finding in run() {
            assert!(finding.value.is_finite(), "{}", finding.name);
        }
    }

    #[test]
    #[ignore]
    fn print() {
        for &rate in &RATES {
            for seed in 0..8 {
                match track(seed, rate) {
                    None => println!("rate {rate} seed {seed}: unstable at the start or never"),
                    Some(t) => println!(
                        "rate {rate} seed {seed}: farthest {:.3}, peaks {:?}, closest {:?}",
                        t.farthest(),
                        t.peaks(),
                        t.closest()
                    ),
                }
            }
        }
    }
}
