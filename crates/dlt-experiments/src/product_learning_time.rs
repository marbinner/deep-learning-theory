//! The time that an infinitely wide two-layer network in the mean-field scaling needs to learn a
//! product of principal components of Gaussian inputs, by its exact population gradient flow.

use crate::{Expected, Experiment, Finding};

/// The Gaussian law of the size of a weight stands on the middles of `CELLS` intervals of the
/// length `CELL`, which reach far beyond the sizes that matter.
const CELLS: usize = 10;
const CELL: f64 = 0.5;

pub static EXPERIMENT: Experiment = Experiment {
    id: "product-learning-time",
    title: "Time that a wide two-layer network needs to learn a product of *q* input directions",
    method: "Follows the population gradient flow of an infinitely wide two-layer network in the mean-field \
             scaling, with the activation √2 cos(*u* + π/4), on centred Gaussian inputs with *d* directions of the \
             variance 1/*d* and with the squared loss. The target is the product of *q* of the directions, each \
             scaled to variance one, so the eigenvalue *μ* is *d*^(−*q*) and the *q*-th derivative of the \
             activation has the Gaussian mean *g* of size exp(−1/2). The signs of all weights are independent \
             and equally likely at the start, and the flow keeps this symmetry, so neurons that differ by it are followed \
             as one. The correlations of two neurons are products of hyperbolic sines and cosines, \
             whose power series are cut after four terms and two terms. The steps are of the fourth-order Runge–Kutta \
             kind, and so short that no output weight and no weight in the target's directions changes by more \
             than about 6 percent of its size plus 0.3; the time at which a level is crossed is interpolated \
             between two steps. \
             All times are given times |*g*|√*μ*. \
             First part: every weight has the size 1, or the output weight has another size *a*. The times are \
             those at which the loss first falls to 9/10 and to 1/10 of its start. The limits are the integral of \
             1/(2√((*a*² + *x*)(1 + *x*)^*q*)) over *x* from 0 to infinity. \
             Second part, with *q* = 2: the weights in the two directions of the target are standard normal, the output \
             weight is standard normal or zero, and the other weights have the size 1. The law of each size stands on \
             a grid of 10 points, from 0.25 to 4.75. \
             The time is the first at which the overlap of the network with the target is 1/2, and the logarithm is \
             that of 1/*μ*. The theorem gives no constants, so the values expected of these times are the middles of \
             the measured ones: that they differ by at most a sixth says that the product with the root of the \
             logarithm changes little while √*μ* falls by a factor of a thousand or more. It does not measure the \
             power of the logarithm.",
    file: file!(),
    run,
};

/// A neuron up to the symmetries of the problem: the output weight, whose sign is that of the
/// product of all its weights in the target's directions, the sizes of those weights, the size of
/// its weights in all other directions, and its share of the network.
#[derive(Clone, Debug)]
struct Neuron {
    output: f64,
    inside: Vec<f64>,
    outside: f64,
    share: f64,
}

/// Inputs with `dimension` directions of the variance `1 / dimension`, and a target that is the
/// product of `degree` of them, each scaled to variance one.
#[derive(Clone, Copy)]
struct Problem {
    dimension: f64,
    degree: usize,
}

/// The powers kept of the hyperbolic sine and of the factor of the other directions.
const SINE: usize = 4;
const REST: usize = 2;

impl Problem {
    fn eigenvalue(self) -> f64 {
        self.dimension.powi(-(self.degree as i32))
    }

    /// The unit of time: the root of the eigenvalue times the mean of the `degree`-th derivative of
    /// the activation, which is exp(-1/2) in size.
    fn rate(self) -> f64 {
        self.eigenvalue().sqrt() * (-0.5f64).exp()
    }

    /// The velocities of all neurons, the overlap of the network with the target, and the loss as
    /// a share of its value at the start.
    fn flow(self, neurons: &[Neuron], velocity: &mut [Neuron]) -> (f64, f64) {
        let k = self.degree;
        let variance = 1.0 / self.dimension;
        let others = self.dimension - k as f64;
        // The correlation of two neurons is a product over the directions: a hyperbolic sine for a
        // direction of the target, and a hyperbolic cosine for any other. Each is a sum of
        // products of powers, so the network is a table of moments of its neurons.
        let factorial = |n: usize| (1..=n).map(|i| i as f64).product::<f64>();
        let sine: Vec<f64> = (0..SINE).map(|p| variance.powi(2 * p as i32 + 1) / factorial(2 * p + 1)).collect();
        let half = 0.5 * others * variance * variance;
        let rest: Vec<f64> = (0..REST).map(|p| half.powi(p as i32) / factorial(p)).collect();
        let cells = SINE.pow(k as u32) * REST;
        let damp = |n: &Neuron| {
            let inside: f64 = n.inside.iter().map(|w| w * w).sum();
            (-0.5 * variance * (inside + others * n.outside * n.outside)).exp()
        };
        let powers = |n: &Neuron, i: usize| -> [f64; SINE] {
            let w = n.inside[i];
            let mut row = [w; SINE];
            for p in 1..SINE {
                row[p] = row[p - 1] * w * w;
            }
            row
        };
        let mut moments = vec![0.0; cells];
        let mut overlap = 0.0;
        let scale = self.eigenvalue().sqrt();
        for n in neurons {
            let size = n.share * n.output * damp(n);
            overlap += size * scale * n.inside.iter().product::<f64>();
            let rows: Vec<[f64; SINE]> = (0..k).map(|i| powers(n, i)).collect();
            for (cell, moment) in moments.iter_mut().enumerate() {
                let mut index = cell / REST;
                let mut value = size * n.outside.powi(2 * (cell % REST) as i32);
                for row in &rows {
                    value *= row[index % SINE];
                    index /= SINE;
                }
                *moment += value;
            }
        }
        for (cell, moment) in moments.iter_mut().enumerate() {
            let mut index = cell / REST;
            *moment *= rest[cell % REST];
            for _ in 0..k {
                *moment *= sine[index % SINE];
                index /= SINE;
            }
        }
        let mut square = 0.0;
        for (n, v) in neurons.iter().zip(velocity) {
            let size = damp(n);
            let target = scale * n.inside.iter().product::<f64>();
            let rows: Vec<[f64; SINE]> = (0..k).map(|i| powers(n, i)).collect();
            // The network's correlation with the neuron, and its logarithmic derivatives.
            let mut value = 0.0;
            let mut inside = vec![0.0; k];
            let mut outside = 0.0;
            for (cell, moment) in moments.iter().enumerate() {
                let mut index = cell / REST;
                let mut term = moment * n.outside.powi(2 * (cell % REST) as i32);
                for row in &rows {
                    term *= row[index % SINE];
                    index /= SINE;
                }
                value += term;
                let mut index = cell / REST;
                for slope in &mut inside {
                    *slope += term * (2 * (index % SINE) + 1) as f64;
                    index /= SINE;
                }
                outside += term * (2 * (cell % REST)) as f64;
            }
            v.output = size * (target - value);
            for ((slope, w), sum) in v.inside.iter_mut().zip(&n.inside).zip(inside).take(k) {
                *slope = n.output * size * ((target - sum) / w - variance * w * (target - value));
            }
            // The gradient in one of the other directions, of which there are `others`.
            v.outside = n.output * size * (-outside / (others * n.outside) - variance * n.outside * (target - value));
            square += n.share * n.output * size * value;
        }
        (overlap, 1.0 - 2.0 * overlap + square)
    }

    /// The times, in the unit above, at which the loss first falls to each of the given shares of
    /// its start and at which the overlap first reaches one half.
    fn times(self, mut neurons: Vec<Neuron>, shares: &[f64]) -> (Vec<f64>, f64) {
        let blank = neurons.clone();
        let mut slopes = [blank.clone(), blank.clone(), blank.clone(), blank.clone()];
        let mut trial = blank;
        let (mut time, mut times, mut half) = (0.0, Vec::new(), f64::NAN);
        // The time, the overlap and the loss one step earlier, to interpolate a crossing.
        let mut before = (0.0, 0.0, 1.0);
        let rate = self.rate();
        while times.len() < shares.len() || half.is_nan() {
            let (overlap, loss) = self.flow(&neurons, &mut slopes[0]);
            let crossing = |from: f64, to: f64, level: f64| before.0 + (time - before.0) * (level - from) / (to - from);
            while times.len() < shares.len() && loss <= shares[times.len()] {
                times.push(crossing(before.2, loss, shares[times.len()]));
            }
            if half.is_nan() && overlap >= 0.5 {
                half = crossing(before.1, overlap, 0.5);
            }
            before = (time, overlap, loss);
            // A step in which no weight changes by more than a few percent of its size.
            let mut fastest: f64 = 0.0;
            for (n, v) in neurons.iter().zip(&slopes[0]) {
                fastest = fastest.max(v.output.abs() / (n.output.abs() + 0.3));
                for (w, u) in n.inside.iter().zip(&v.inside) {
                    fastest = fastest.max(u.abs() / (w.abs() + 0.3));
                }
            }
            let step = (0.06 / fastest).min(0.03 / rate);
            for stage in 0..3 {
                let part = if stage < 2 { 0.5 * step } else { step };
                shift(&neurons, &slopes[stage], part, &mut trial);
                self.flow(&trial, &mut slopes[stage + 1]);
            }
            for (stage, weight) in [1.0, 2.0, 2.0, 1.0].into_iter().enumerate() {
                let from = neurons.clone();
                shift(&from, &slopes[stage], step * weight / 6.0, &mut neurons);
            }
            time += step * rate;
        }
        (times, half)
    }
}

/// `to` becomes `from` moved along `velocity` for the time `step`.
fn shift(from: &[Neuron], velocity: &[Neuron], step: f64, to: &mut [Neuron]) {
    for ((n, v), t) in from.iter().zip(velocity).zip(to) {
        t.output = n.output + step * v.output;
        t.outside = n.outside + step * v.outside;
        for (i, w) in t.inside.iter_mut().enumerate() {
            *w = n.inside[i] + step * v.inside[i];
        }
    }
}

/// The start at which every weight has the size one, except the output weights, and all signs are
/// equally likely.
fn signs(degree: usize, output: f64) -> Vec<Neuron> {
    [1.0, -1.0]
        .into_iter()
        .map(|sign| Neuron {
            output: sign * output,
            inside: vec![1.0; degree],
            outside: 1.0,
            share: 0.5,
        })
        .collect()
}

/// In how many different orders the values of a sorted list can stand.
fn orders(sorted: &[f64]) -> f64 {
    let mut count = 1.0;
    let mut same = 0.0;
    for (place, value) in sorted.iter().enumerate() {
        same = if place > 0 && sorted[place - 1] == *value {
            same + 1.0
        } else {
            1.0
        };
        count *= (place + 1) as f64 / same;
    }
    count
}

/// The start at which the weights in the directions of the target are Gaussian, and the output
/// weight is Gaussian too or zero. The law of the sizes stands on a grid.
fn gaussian(degree: usize, output: bool) -> Vec<Neuron> {
    let weights = degree + usize::from(output);
    let mut neurons = Vec::new();
    for cell in 0..CELLS.pow(weights as u32) {
        let mut index = cell;
        let mut inside: Vec<f64> = (0..weights)
            .map(|_| {
                let size = CELL * ((index % CELLS) as f64 + 0.5);
                index /= CELLS;
                size
            })
            .collect();
        let mut share = (-0.5 * inside.iter().map(|x| x * x).sum::<f64>()).exp();
        let size = if output { inside.pop().unwrap_or(0.0) } else { 0.0 };
        // Neurons that differ by the order of the target's directions are followed as one.
        if inside.windows(2).any(|pair| pair[0] > pair[1]) {
            continue;
        }
        share *= orders(&inside);
        let signs: &[f64] = if output { &[1.0, -1.0] } else { &[1.0] };
        for sign in signs {
            neurons.push(Neuron {
                output: sign * size,
                inside: inside.clone(),
                outside: 1.0,
                share,
            });
        }
    }
    let total: f64 = neurons.iter().map(|n| n.share).sum();
    neurons.iter_mut().for_each(|n| n.share /= total);
    neurons
}

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    // The limits are the integral from 0 to infinity of dx / (2 sqrt((a^2 + x)(1 + x)^k)).
    let larger = (2.0 + 3f64.sqrt()).ln() / 3f64.sqrt();
    for (degree, output, dimension, limit) in [
        (2, 1.0, 512.0, 1.0),
        (2, 1.0, 131_072.0, 1.0),
        (2, 2.0, 131_072.0, larger),
        (3, 1.0, 512.0, 0.5),
        (3, 1.0, 8192.0, 0.5),
    ] {
        let (times, _) = Problem { dimension, degree }.times(signs(degree, output), &[0.9, 0.1]);
        let within = if dimension < 1000.0 { 0.25 } else { 0.05 } * limit;
        for (time, share) in times.into_iter().zip(["9/10", "1/10"]) {
            findings.push(Finding {
                name: format!("*q* = {degree}, |*a*| = {output}, *d* = {dimension}: time to {share} of the loss"),
                value: time,
                expected: Expected::Near { value: limit, within },
            });
        }
    }
    let starts = [
        ("Gaussian output weights", true, 2.8, vec![32.0, 1024.0, 32_768.0]),
        ("output weights zero", false, 3.5, vec![32.0, 1024.0, 32_768.0, 1_048_576.0]),
    ];
    for (start, output, middle, dimensions) in starts {
        let mut halves = Vec::new();
        for dimension in dimensions {
            let problem = Problem { dimension, degree: 2 };
            let (_, half) = problem.times(gaussian(2, output), &[]);
            halves.push(half);
            findings.push(Finding {
                name: format!(
                    "Gaussian start, {start}, *q* = 2, *d* = {dimension}: time to an overlap of 1/2, times the root of the logarithm"
                ),
                value: half * (1.0 / problem.eigenvalue()).ln().sqrt(),
                expected: Expected::Near {
                    value: middle,
                    within: middle / 6.0,
                },
            });
        }
        findings.push(Finding {
            name: format!("Gaussian start, {start}, *q* = 2: time at *d* = 32768 over the time at *d* = 32"),
            value: halves[2] / halves[0],
            expected: Expected::AtMost(0.5),
        });
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loss as a share of its start and the velocities, by sums over all pairs of neurons
    /// without expansions.
    fn exact_loss(problem: Problem, neurons: &[Neuron]) -> f64 {
        let variance = 1.0 / problem.dimension;
        let others = problem.dimension - problem.degree as f64;
        let damp = |n: &Neuron| {
            let inside: f64 = n.inside.iter().map(|w| w * w).sum();
            (-0.5 * variance * (inside + others * n.outside * n.outside)).exp()
        };
        let mut loss = 1.0;
        for n in neurons {
            let product: f64 = n.inside.iter().product();
            loss -= 2.0 * n.share * n.output * damp(n) * problem.eigenvalue().sqrt() * product;
            for m in neurons {
                let inside: f64 = n.inside.iter().zip(&m.inside).map(|(w, u)| (variance * w * u).sinh()).product();
                let outside = (others * (variance * n.outside * m.outside).cosh().ln()).exp();
                loss += n.share * m.share * n.output * m.output * damp(n) * damp(m) * inside * outside;
            }
        }
        loss
    }

    #[test]
    fn the_flow_is_the_gradient_of_the_loss() {
        let problem = Problem {
            dimension: 32.0,
            degree: 2,
        };
        let neurons = vec![
            Neuron {
                output: 1.4,
                inside: vec![1.2, 2.1],
                outside: 1.1,
                share: 0.3,
            },
            Neuron {
                output: -0.6,
                inside: vec![0.7, 0.4],
                outside: 0.9,
                share: 0.7,
            },
        ];
        let mut velocity = neurons.clone();
        let (_, loss) = problem.flow(&neurons, &mut velocity);
        let exact = exact_loss(problem, &neurons);
        assert!((loss - exact).abs() < 1e-6, "{loss} against {exact}");
        // The velocity of a weight is minus the derivative of half the loss, over its neuron's
        // share. Moving all other directions at once multiplies the derivative by their number.
        let step = 1e-4;
        let slope = |change: &dyn Fn(&mut Neuron, f64)| {
            let at = |sign: f64| {
                let mut moved = neurons.clone();
                change(&mut moved[0], sign * step);
                exact_loss(problem, &moved)
            };
            -(at(1.0) - at(-1.0)) / (2.0 * step) / 2.0 / 0.3
        };
        let output = slope(&|n, by| n.output += by);
        let inside = slope(&|n, by| n.inside[1] += by);
        let outside = slope(&|n, by| n.outside += by) / 30.0;
        assert!((velocity[0].output - output).abs() < 1e-6, "{} {output}", velocity[0].output);
        assert!((velocity[0].inside[1] - inside).abs() < 1e-6, "{} {inside}", velocity[0].inside[1]);
        assert!((velocity[0].outside - outside).abs() < 1e-6, "{} {outside}", velocity[0].outside);
    }
}
