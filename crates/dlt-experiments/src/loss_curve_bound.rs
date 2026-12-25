//! The training loss of homogeneous networks against the curve that no such network can beat.

use std::cell::Cell;

use dlt_figures::rng::Rng;

use crate::integrate::until;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 1618;
const EXAMPLES: usize = 8;

pub static EXPERIMENT: Experiment = Experiment {
    id: "loss-curve-lower-bound",
    title: "Training loss of networks without biases, against the lower bound of the theorem",
    method: "Gradient flow with weight decay on all weights, solved together with the scalar equation of the bound by the \
             method of Dormand and Prince with a relative error of 10⁻⁸ per step, up to the time at which the bound has \
             fallen to a hundredth of the loss of the output zero, or to 20 times the time at which it has fallen to half \
             of it. The products have one example with the input 1 and three factors of size 0.1. For the squared loss \
             the label is 1, and the weight decay is 0 or 0.02. For 4 classes the last factor is a vector of 4 weights \
             along *g*₀. The networks have 3 layers, 6 units in each hidden layer, 3 outputs, 8 examples with 4 standard \
             normal inputs, and normal weights of standard deviation 0.03 at the start. The labels are standard normal \
             for the squared loss, and the 3 classes are given to the examples in turn. The weight decay, where there is \
             one, is 0.01 for the linear network and 0.002 for the ReLU network. The constant *γ* is the largest singular \
             value of the mean of *g*₀*x*ᵀ for the linear network. For the ReLU networks the mean of ‖*g*₀‖‖*x*‖ takes \
             its place, which is an upper bound of *γ*. Their bound is therefore lower than that of the theorem, and part \
             of the second number comes from this. For the networks the first number is the smallest difference between \
             the loss and the bound after any step, as a share of the loss of the output zero. It is smallest at the \
             start, where both are close to that loss. For the products it is the largest difference in size until the \
             pull is largest. The second number is the time at which the loss has fallen by a tenth, over the time at \
             which the bound has.",
    file: file!(),
    run,
};

#[derive(Clone, Copy, PartialEq)]
enum Loss {
    /// Half the squared error.
    Squared,
    CrossEntropy,
}

/// The two functions of the theorem at a coupling: the least loss and the largest pull. `scale` is the mean squared norm of the labels or the number of classes.
fn limits(loss: Loss, scale: f64, coupling: f64) -> (f64, f64) {
    match loss {
        Loss::Squared => (
            0.5 * (scale - coupling).max(0.0).powi(2) / scale,
            if coupling < 0.5 * scale {
                coupling * (1.0 - coupling / scale)
            } else {
                0.25 * scale
            },
        ),
        Loss::CrossEntropy => {
            let others = scale - 1.0;
            let lead = scale / others * coupling;
            let best = largest_pull(others) + 1.0;
            let at = lead.min(best);
            ((others * (-lead).exp()).ln_1p(), others * at / (others + at.exp()))
        }
    }
}

/// The largest pull v, the solution of v exp(v + 1) = C − 1.
fn largest_pull(others: f64) -> f64 {
    let (mut low, mut high) = (0.0f64, others);
    for _ in 0..100 {
        let middle = 0.5 * (low + high);
        if middle * (middle + 1.0).exp() < others {
            low = middle
        } else {
            high = middle
        }
    }
    low
}

struct Network {
    sizes: Vec<usize>,
    rectified: bool,
    loss: Loss,
    /// Inputs and targets. For classes the target is the unit vector of the class.
    examples: Vec<(Vec<f64>, Vec<f64>)>,
}

impl Network {
    fn layers(&self) -> usize {
        self.sizes.len() - 1
    }

    /// The loss of a prediction and the pull on it, the negative gradient.
    fn loss(&self, prediction: &[f64], target: &[f64]) -> (f64, Vec<f64>) {
        match self.loss {
            Loss::Squared => {
                let pull: Vec<f64> = target.iter().zip(prediction).map(|(y, f)| y - f).collect();
                (0.5 * pull.iter().map(|e| e * e).sum::<f64>(), pull)
            }
            Loss::CrossEntropy => {
                let top = prediction.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let total: f64 = prediction.iter().map(|z| (z - top).exp()).sum();
                let chance: Vec<f64> = prediction.iter().map(|z| (z - top).exp() / total).collect();
                let value = -target
                    .iter()
                    .zip(&chance)
                    .map(|(y, q)| if *y > 0.0 { y * q.ln() } else { 0.0 })
                    .sum::<f64>();
                (value, target.iter().zip(&chance).map(|(y, q)| y - q).collect())
            }
        }
    }

    /// The mean loss, and the descent direction without weight decay.
    fn descend(&self, weights: &[f64], out: &mut [f64]) -> f64 {
        out.fill(0.0);
        let mut mean = 0.0;
        let share = 1.0 / self.examples.len() as f64;
        for (x, y) in &self.examples {
            let mut values = vec![x.clone()];
            let mut at = 0;
            for layer in 0..self.layers() {
                let (inputs, outputs) = (self.sizes[layer], self.sizes[layer + 1]);
                let matrix = &weights[at..at + inputs * outputs];
                let below = &values[layer];
                let last = layer + 1 == self.layers();
                let next = matrix
                    .chunks(inputs)
                    .map(|row| row.iter().zip(below).map(|(a, b)| a * b).sum::<f64>())
                    .map(|h| if self.rectified && !last { h.max(0.0) } else { h })
                    .collect();
                values.push(next);
                at += inputs * outputs;
            }
            let (value, mut back) = self.loss(&values[self.layers()], y);
            mean += share * value;
            for layer in (0..self.layers()).rev() {
                let (inputs, outputs) = (self.sizes[layer], self.sizes[layer + 1]);
                at -= inputs * outputs;
                let mut below = vec![0.0; inputs];
                for i in 0..outputs {
                    for j in 0..inputs {
                        out[at + i * inputs + j] += share * back[i] * values[layer][j];
                        below[j] += back[i] * weights[at + i * inputs + j];
                    }
                }
                if self.rectified && layer > 0 {
                    below
                        .iter_mut()
                        .zip(&values[layer])
                        .for_each(|(b, v)| *b = if *v > 0.0 { *b } else { 0.0 });
                }
                back = below;
            }
        }
        mean
    }

    /// The pull on the output zero, for every example.
    fn first_pulls(&self) -> Vec<Vec<f64>> {
        let zero = vec![0.0; self.sizes[self.layers()]];
        self.examples.iter().map(|(_, y)| self.loss(&zero, y).1).collect()
    }

    /// The strongest coupling, or for a ReLU network an upper bound of it.
    fn strongest_coupling(&self) -> f64 {
        let share = 1.0 / self.examples.len() as f64;
        let pulls = self.first_pulls();
        if self.rectified {
            let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
            return self.examples.iter().zip(&pulls).map(|((x, _), g)| share * norm(g) * norm(x)).sum();
        }
        let (inputs, outputs) = (self.sizes[0], self.sizes[self.layers()]);
        let entry = |i: usize, j: usize| self.examples.iter().zip(&pulls).map(|((x, _), g)| share * g[i] * x[j]).sum::<f64>();
        let matrix: Vec<Vec<f64>> = (0..outputs).map(|i| (0..inputs).map(|j| entry(i, j)).collect()).collect();
        // The largest singular value, by the power iteration.
        let mut right: Vec<f64> = (0..inputs).map(|j| 1.0 + 0.1 * j as f64).collect();
        let mut size = 0.0;
        for _ in 0..2000 {
            let left: Vec<f64> = matrix.iter().map(|row| row.iter().zip(&right).map(|(a, b)| a * b).sum()).collect();
            right = (0..inputs).map(|j| (0..outputs).map(|i| matrix[i][j] * left[i]).sum()).collect();
            size = right.iter().map(|x| x * x).sum::<f64>().sqrt();
            right.iter_mut().for_each(|x| *x /= size);
        }
        size.sqrt()
    }

    /// The scale that the functions of the theorem need.
    fn scale(&self) -> f64 {
        match self.loss {
            Loss::Squared => {
                self.examples.iter().map(|(_, y)| y.iter().map(|v| v * v).sum::<f64>()).sum::<f64>() / self.examples.len() as f64
            }
            Loss::CrossEntropy => self.sizes[self.layers()] as f64,
        }
    }
}

/// The smallest difference between the loss and the bound over the run, the largest one until
/// the pull is largest, and the time at which the loss has fallen by a tenth over that of the bound.
/// The differences are shares of the loss of the output zero.
fn compare(network: &Network, start: &[f64], decay: f64) -> (f64, f64, f64) {
    let layers = network.layers() as f64;
    let (scale, strongest) = (network.scale(), network.strongest_coupling());
    let zero = limits(network.loss, scale, 0.0).0;
    let bound = |size: f64| limits(network.loss, scale, strongest * size.powf(0.5 * layers));
    let field = |state: &[f64], out: &mut [f64]| {
        let (weights, size) = state.split_at(state.len() - 1);
        let count = weights.len();
        network.descend(weights, &mut out[..count]);
        out[..count].iter_mut().zip(weights).for_each(|(slot, w)| *slot -= decay * w);
        out[count] = 2.0 * bound(size[0]).1 - 2.0 * decay * size[0];
    };
    let mut state = start.to_vec();
    state.push(start.iter().map(|w| w * w).sum::<f64>() / layers);
    let count = start.len();
    let loss = |state: &[f64]| network.descend(&state[..count], &mut vec![0.0; count]);
    let time = |stop: &dyn Fn(&[f64]) -> bool, end: f64| until(field, state.clone(), end, 1e-8, stop).map(|(time, _)| time);
    let first = time(&|state| bound(state[count]).0 <= 0.9 * zero, f64::INFINITY).expect("the bound falls");
    let half = time(&|state| bound(state[count]).0 <= 0.5 * zero, 100.0 * first).unwrap_or(10.0 * first);
    let learned = time(&|state| loss(state) <= 0.9 * zero, 100.0 * first).unwrap_or(f64::INFINITY);
    let (least, largest) = (Cell::new(f64::INFINITY), Cell::new(0.0f64));
    let full = limits(network.loss, scale, 1e3).1;
    time(
        &|state| {
            let (below, pull) = bound(state[count]);
            let gap = (loss(state) - below) / zero;
            least.set(least.get().min(gap));
            if pull < full {
                largest.set(largest.get().max(gap.abs()));
            }
            below <= 0.01 * zero
        },
        20.0 * half,
    );
    (least.get(), largest.get(), learned / first)
}

fn run() -> Vec<Finding> {
    let mut rng = Rng::new(SEED);
    let mut found = Vec::new();
    // Products of weights: the first layers are single weights, and the last one points along the pull.
    let chain = |sizes: Vec<usize>, loss: Loss, target: Vec<f64>| Network {
        sizes,
        rectified: false,
        loss,
        examples: vec![(vec![1.0], target)],
    };
    let products = [
        (
            "product of 3 weights, squared loss",
            chain(vec![1, 1, 1, 1], Loss::Squared, vec![1.0]),
            0.0,
        ),
        (
            "product of 3 weights, squared loss, weight decay",
            chain(vec![1, 1, 1, 1], Loss::Squared, vec![1.0]),
            0.02,
        ),
        (
            "product of 3 weights, 4 classes",
            chain(vec![1, 1, 1, 4], Loss::CrossEntropy, vec![1.0, 0.0, 0.0, 0.0]),
            0.0,
        ),
    ];
    for (name, network, decay) in products {
        let pull = &network.first_pulls()[0];
        let length = pull.iter().map(|g| g * g).sum::<f64>().sqrt();
        let start: Vec<f64> = [0.1, 0.1].into_iter().chain(pull.iter().map(|g| 0.1 * g / length)).collect();
        let (_, largest, ratio) = compare(&network, &start, decay);
        found.push(Finding {
            name: format!("{name}: largest difference from the bound"),
            value: largest,
            expected: Expected::AtMost(1e-5),
        });
        found.push(Finding {
            name: format!("{name}: time to lose a tenth, over that of the bound"),
            value: ratio,
            expected: Expected::Near { value: 1.0, within: 1e-4 },
        });
    }
    let inputs: Vec<Vec<f64>> = (0..EXAMPLES).map(|_| (0..4).map(|_| rng.normal()).collect()).collect();
    let numbers: Vec<Vec<f64>> = (0..EXAMPLES).map(|_| (0..3).map(|_| rng.normal()).collect()).collect();
    let classes: Vec<Vec<f64>> = (0..EXAMPLES).map(|i| (0..3).map(|c| f64::from(i % 3 == c)).collect()).collect();
    let cases = [
        ("linear network, squared loss", false, Loss::Squared, 0.0),
        ("linear network, squared loss, weight decay", false, Loss::Squared, 0.01),
        ("ReLU network, squared loss", true, Loss::Squared, 0.0),
        ("ReLU network, 3 classes", true, Loss::CrossEntropy, 0.0),
        ("ReLU network, 3 classes, weight decay", true, Loss::CrossEntropy, 0.002),
    ];
    for (name, rectified, loss, decay) in cases {
        let targets = if loss == Loss::Squared { &numbers } else { &classes };
        let network = Network {
            sizes: vec![4, 6, 6, 3],
            rectified,
            loss,
            examples: inputs.iter().cloned().zip(targets.iter().cloned()).collect(),
        };
        let start: Vec<f64> = (0..4 * 6 + 6 * 6 + 6 * 3).map(|_| 0.03 * rng.normal()).collect();
        let (least, _, ratio) = compare(&network, &start, decay);
        found.push(Finding {
            name: format!("{name}: smallest difference between the loss and the bound, reached at the start"),
            value: least,
            expected: Expected::AtLeast(-1e-9),
        });
        found.push(Finding {
            name: format!("{name}: time to lose a tenth, over that of the bound"),
            value: ratio,
            expected: Expected::AtLeast(1.0),
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_descent_direction_is_that_of_the_loss() {
        let mut rng = Rng::new(5);
        for (rectified, loss) in [(false, Loss::Squared), (true, Loss::CrossEntropy)] {
            let network = Network {
                sizes: vec![3, 4, 3],
                rectified,
                loss,
                examples: (0..4)
                    .map(|i| {
                        (
                            (0..3).map(|_| rng.normal()).collect(),
                            (0..3).map(|c| f64::from(i % 3 == c)).collect(),
                        )
                    })
                    .collect(),
            };
            let weights: Vec<f64> = (0..24).map(|_| rng.normal()).collect();
            let mut down = vec![0.0; 24];
            network.descend(&weights, &mut down);
            for i in 0..24 {
                let at = |h: f64| {
                    let mut moved = weights.clone();
                    moved[i] += h;
                    network.descend(&moved, &mut [0.0; 24])
                };
                let slope = (at(1e-6) - at(-1e-6)) / 2e-6;
                assert!((slope + down[i]).abs() < 1e-7, "{i}: {slope} against {}", -down[i]);
            }
        }
    }

    #[test]
    fn no_logits_beat_the_two_limits() {
        // Random logits, scaled over a wide range, for unbalanced classes.
        let mut rng = Rng::new(9);
        let network = Network {
            sizes: vec![1, 4],
            rectified: false,
            loss: Loss::CrossEntropy,
            examples: (0..3).map(|c| (vec![1.0], (0..4).map(|k| f64::from(k == c)).collect())).collect(),
        };
        let pulls = network.first_pulls();
        for _ in 0..20_000 {
            let scale = 4.0 * rng.normal().exp();
            let (mut coupling, mut pull, mut loss) = (0.0, 0.0, 0.0);
            for ((_, y), first) in network.examples.iter().zip(&pulls) {
                let logits: Vec<f64> = (0..4).map(|k| scale * (rng.normal() + 1.5 * y[k])).collect();
                let (value, back) = network.loss(&logits, y);
                coupling += first.iter().zip(&logits).map(|(a, b)| a * b).sum::<f64>() / 3.0;
                pull += back.iter().zip(&logits).map(|(a, b)| a * b).sum::<f64>() / 3.0;
                loss += value / 3.0;
            }
            if coupling >= 0.0 {
                let (least, largest) = limits(Loss::CrossEntropy, 4.0, coupling);
                assert!(
                    loss >= least - 1e-12 && pull <= largest + 1e-12,
                    "{coupling}: {loss} {least} {pull} {largest}"
                );
            }
        }
    }
}
