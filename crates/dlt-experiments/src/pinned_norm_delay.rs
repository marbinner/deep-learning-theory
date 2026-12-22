//! How long a network whose parameter norm is held fixed takes to generalize on modular
//! addition, as a function of the norm, under the cross-entropy loss and under the squared loss.

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

/// The modulus and the width.
const MODULUS: usize = 23;
const WIDTH: usize = 64;
/// The share of the pairs that is trained on.
const SHARE: f64 = 0.7;
const SEEDS: [u64; 4] = [0, 1, 2, 3];
/// The norm at which the training set is fitted, and the norms held from there on.
const FITTED: f64 = 22.0;
const NORMS: [f64; 3] = [32.0, 40.0, 48.0];
/// The same for the squared loss, whose targets fix the scale of the outputs.
const SQUARED_FITTED: f64 = 12.0;
const SQUARED_NORMS: [f64; 2] = [12.0, 18.0];
/// The test accuracies at which the network counts as generalizing: the one that the statement
/// is about, and a lower one that shows how much the choice matters.
const GENERALIZED: f64 = 0.9;
const LOWER: f64 = 0.8;
/// The largest step, as a share of the norm.
const TURN: f64 = 0.02;
/// How many steps a run may take before it counts as one that does not get there.
const STEPS: usize = 4000;
/// The square of the largest operator norm that the Jacobian matrix of the outputs has at a unit
/// vector of parameters. On one pair with the sums *s* and the weights *V* of the second layer it
/// is the maximum of |s²|² + 8 |s Vᵀw|² over unit vectors *w*, which is largest when one unit has
/// all of the norm: then it is 8 x - 3 x² for x = s², at most 16/3.
const JACOBIAN: f64 = 16.0 / 3.0;

pub static EXPERIMENT: Experiment = Experiment {
    id: "pinned-norm-delay",
    title: "Time to generalize at a fixed parameter norm on addition modulo 23",
    method: "A network without biases whose output for the residue *k* on the pair (*a*, *b*) is the \
             sum over 64 units *j* of *V*[*k*, *j*] (*A*[*a*, *j*] + *B*[*b*, *j*])², which is homogeneous \
             of order 3 in its 4416 parameters. The task is addition modulo 23, with 370 of the 529 \
             pairs, drawn at random, for training and the other 159 for testing. The entries start as \
             independent normal variables and are rescaled to the norm 22. The network is trained on the \
             mean cross-entropy by gradient flow on the sphere of that norm until every training pair is \
             classified correctly. From this one state the parameters are rescaled to the norm 32, 40 or \
             48, and the flow on the sphere of that norm runs until the test accuracy is 0.9; the time of \
             the flow is the delay. The time at which it passes 0.8 is recorded too. The lower bound for the \
             delay is *τ*² (1/*l* − 1/*l*₀) / (2 *G*² *r*⁴) at the norm *r* and the temperature *τ*, with \
             the losses *l*₀ and *l* at the start and at the end of the delay and *G*² = 16/3. The flow is followed \
             by Euler steps, each at most 0.02 of the norm long and at most 1.05 times as long as the one \
             before; a step that raises the loss is undone and taken again at about half the length. A run is \
             stopped after 4000 steps, and all runs of these seeds arrive before that. One run at \
             the norm 48 divides the outputs by the temperature (48/32)³. For the squared loss, half the \
             squared distance to the one-hot label averaged over the pairs, the network is fitted at the \
             norm 12 and held at the norms 12 and 18. All of it is done for 4 seeds, each with its own \
             split and its own start.",
    file: file!(),
    run,
};

#[derive(Clone, Copy, PartialEq)]
enum Loss {
    CrossEntropy,
    Squared,
}

/// A training problem: the pairs, and how the outputs enter the loss.
struct Problem {
    train: Vec<(usize, usize)>,
    test: Vec<(usize, usize)>,
    loss: Loss,
    /// What the outputs are divided by before the loss.
    temperature: f64,
}

/// What one pass over a set of pairs says about the parameters.
#[derive(Clone, Copy)]
struct Fit {
    loss: f64,
    accuracy: f64,
    /// The smallest difference between the output of the right residue and the largest other.
    margin: f64,
}

/// The state of a run when its test accuracy first reaches a level.
#[derive(Clone, Copy)]
struct Arrival {
    time: f64,
    /// The smallest training margin divided by the cube of the norm.
    margin: f64,
    /// What the theorem on the time to a margin says that the time has to be at least, computed
    /// from the training loss at the start and now. It is about the cross-entropy loss.
    bound: f64,
}

/// What one seed gives under one loss.
struct Runs {
    /// The test accuracy of the network that has just fitted its training set.
    start: f64,
    /// For each norm and temperature, the arrivals at the lower accuracy and at the accuracy that
    /// counts as generalizing.
    held: Vec<[Arrival; 2]>,
}

fn norm(vector: &[f64]) -> f64 {
    vector.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// Puts the parameters on the sphere of the given radius, without turning them.
fn rescale(theta: &mut [f64], radius: f64) {
    let factor = radius / norm(theta);
    theta.iter_mut().for_each(|x| *x *= factor);
}

impl Problem {
    /// The outputs for all residues on one pair. Leaves the sums that the units square in `sums`.
    fn outputs(theta: &[f64], (a, b): (usize, usize), sums: &mut [f64], out: &mut [f64]) {
        let (first, second) = theta.split_at(2 * MODULUS * WIDTH);
        let left = &first[a * WIDTH..][..WIDTH];
        let right = &first[(MODULUS + b) * WIDTH..][..WIDTH];
        for ((sum, x), y) in sums.iter_mut().zip(left).zip(right) {
            *sum = x + y;
        }
        for (value, weights) in out.iter_mut().zip(second.chunks_exact(WIDTH)) {
            *value = weights.iter().zip(&*sums).map(|(v, s)| v * s * s).sum();
        }
    }

    /// The loss, the accuracy and the margin on the training pairs, and the gradient of the loss.
    fn gradient(&self, theta: &[f64], gradient: &mut [f64]) -> Fit {
        gradient.fill(0.0);
        let (first, second) = gradient.split_at_mut(2 * MODULUS * WIDTH);
        let weights = &theta[2 * MODULUS * WIDTH..];
        let count = self.train.len() as f64;
        let (mut sums, mut back) = ([0.0; WIDTH], [0.0; WIDTH]);
        let mut out = [0.0; MODULUS];
        let mut fit = Fit {
            loss: 0.0,
            accuracy: 0.0,
            margin: f64::INFINITY,
        };
        for &(a, b) in &self.train {
            Problem::outputs(theta, (a, b), &mut sums, &mut out);
            let label = (a + b) % MODULUS;
            let margin = out[label] - largest_other(&out, label);
            fit.margin = fit.margin.min(margin);
            fit.accuracy += f64::from(u8::from(margin > 0.0)) / count;
            fit.loss += self.blame(&mut out, label) / count;
            back.fill(0.0);
            for ((&error, row), slope) in out.iter().zip(weights.chunks_exact(WIDTH)).zip(second.chunks_exact_mut(WIDTH)) {
                let error = error / count;
                for j in 0..WIDTH {
                    back[j] += error * row[j];
                    slope[j] += error * sums[j] * sums[j];
                }
            }
            for j in 0..WIDTH {
                let slope = 2.0 * back[j] * sums[j];
                first[a * WIDTH + j] += slope;
                first[(MODULUS + b) * WIDTH + j] += slope;
            }
        }
        fit
    }

    /// Turns the outputs on one pair into the derivatives of its loss, and returns the loss. The
    /// loss and the error at the label are computed from the other residues, so that neither is
    /// lost to rounding when the label has nearly all of the probability.
    fn blame(&self, out: &mut [f64; MODULUS], label: usize) -> f64 {
        out.iter_mut().for_each(|value| *value /= self.temperature);
        let loss = match self.loss {
            Loss::Squared => {
                out[label] -= 1.0;
                out.iter().map(|e| e * e).sum::<f64>() / 2.0
            }
            Loss::CrossEntropy => {
                let top = out.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let right = (out[label] - top).exp();
                out[label] = f64::NEG_INFINITY;
                out.iter_mut().for_each(|value| *value = (*value - top).exp());
                let others: f64 = out.iter().sum();
                let all = right + others;
                out.iter_mut().for_each(|value| *value /= all);
                out[label] = -others / all;
                (others / right).ln_1p()
            }
        };
        out.iter_mut().for_each(|error| *error /= self.temperature);
        loss
    }

    fn test_accuracy(&self, theta: &[f64]) -> f64 {
        let (mut sums, mut out) = ([0.0; WIDTH], [0.0; MODULUS]);
        let right = self.test.iter().filter(|&&(a, b)| {
            Problem::outputs(theta, (a, b), &mut sums, &mut out);
            let label = (a + b) % MODULUS;
            out[label] > largest_other(&out, label)
        });
        right.count() as f64 / self.test.len() as f64
    }

    /// Follows gradient flow on the sphere through `theta` until `done` holds, which sees each
    /// state and its time. Says whether that happened.
    fn flow(&self, theta: &mut [f64], mut done: impl FnMut(&[f64], &Fit, f64) -> bool) -> bool {
        let radius = norm(theta);
        let mut gradient = vec![0.0; theta.len()];
        let mut before = theta.to_vec();
        let (mut time, mut last, mut longest) = (0.0, 0.0, f64::INFINITY);
        let mut loss = f64::INFINITY;
        for _ in 0..STEPS {
            let fit = self.gradient(theta, &mut gradient);
            if fit.loss > loss * (1.0 + 1e-12) {
                theta.copy_from_slice(&before);
                time -= last;
                longest = last / 2.0;
                loss = f64::INFINITY;
                continue;
            }
            if done(theta, &fit, time) {
                return true;
            }
            loss = fit.loss;
            before.copy_from_slice(theta);
            let radial = theta.iter().zip(&gradient).map(|(x, g)| x * g).sum::<f64>() / (radius * radius);
            for (g, x) in gradient.iter_mut().zip(&*theta) {
                *g -= radial * x;
            }
            last = (TURN * radius / norm(&gradient)).min(longest * 1.05);
            longest = last;
            for (x, g) in theta.iter_mut().zip(&gradient) {
                *x -= last * g;
            }
            rescale(theta, radius);
            time += last;
        }
        false
    }

    /// Holds the norm of a fitted network at a value until it generalizes.
    fn hold(&self, fitted: &[f64], radius: f64) -> [Arrival; 2] {
        let mut theta = fitted.to_vec();
        rescale(&mut theta, radius);
        let mut arrivals = Vec::new();
        let mut first = None;
        self.flow(&mut theta, |theta, fit, time| {
            let first = *first.get_or_insert(fit.loss);
            let accuracy = self.test_accuracy(theta);
            while arrivals.len() < 2 && accuracy >= [LOWER, GENERALIZED][arrivals.len()] {
                arrivals.push(Arrival {
                    time,
                    margin: fit.margin / radius.powi(3),
                    bound: (1.0 / fit.loss - 1.0 / first) * self.temperature.powi(2) / (2.0 * JACOBIAN * radius.powi(4)),
                });
            }
            arrivals.len() == 2
        });
        arrivals.try_into().ok().expect("the network generalizes")
    }
}

fn largest_other(out: &[f64; MODULUS], label: usize) -> f64 {
    let others = out.iter().enumerate().filter(|&(k, _)| k != label);
    others.map(|(_, &value)| value).fold(f64::NEG_INFINITY, f64::max)
}

/// A split of the pairs and a start, the network fitted at one norm, and the arrivals at the
/// others: each a norm and a temperature.
fn runs(seed: u64, loss: Loss, fitted: f64, held: &[(f64, f64)]) -> Runs {
    let mut random = Rng::new(seed);
    let mut pairs: Vec<_> = (0..MODULUS * MODULUS).map(|i| (i / MODULUS, i % MODULUS)).collect();
    for i in (1..pairs.len()).rev() {
        let j = (random.uniform() * (i + 1) as f64) as usize;
        pairs.swap(i, j);
    }
    let test = pairs.split_off((SHARE * pairs.len() as f64).round() as usize);
    let mut problem = Problem {
        train: pairs,
        test,
        loss,
        temperature: 1.0,
    };
    let mut theta: Vec<f64> = (0..3 * MODULUS * WIDTH).map(|_| random.normal()).collect();
    rescale(&mut theta, fitted);
    let fits = problem.flow(&mut theta, |_, fit, _| fit.accuracy > 1.0 - 1e-9);
    assert!(fits, "the training set is fitted");
    Runs {
        start: problem.test_accuracy(&theta),
        held: held
            .iter()
            .map(|&(radius, temperature)| {
                problem.temperature = temperature;
                problem.hold(&theta, radius)
            })
            .collect(),
    }
}

/// The smallest and the largest of some numbers.
fn range(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(v), high.max(v)))
}

fn run() -> Vec<Finding> {
    let mut held = NORMS.map(|radius| (radius, 1.0)).to_vec();
    held.push((NORMS[2], (NORMS[2] / NORMS[0]).powi(3)));
    let squared = SQUARED_NORMS.map(|radius| (radius, 1.0));
    // One thread for each seed: a run depends on its seed alone.
    let all: Vec<(Runs, Runs)> = std::thread::scope(|scope| {
        let threads = SEEDS.map(|seed| {
            let held = &held;
            scope.spawn(move || {
                (
                    runs(seed, Loss::CrossEntropy, FITTED, held),
                    runs(seed, Loss::Squared, SQUARED_FITTED, &squared),
                )
            })
        });
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });

    let cubes = NORMS.map(|radius| radius.powi(3));
    let time = |runs: &Runs, i: usize, level: usize| runs.held[i][level].time;
    // The slope of the logarithm of the delay in the cube of the norm.
    let slope = |runs: &Runs, i: usize, j: usize, level: usize| (time(runs, j, level) / time(runs, i, level)).ln() / (cubes[j] - cubes[i]);
    let rate = |level: usize| range(all.iter().map(|(e, _)| slope(e, 0, 2, level) / e.held[2][level].margin));
    let starts = range(all.iter().map(|(e, _)| e.start));
    let squared_starts = range(all.iter().map(|(_, s)| s.start));
    let growth = range(all.iter().map(|(e, _)| time(e, 2, 1) / time(e, 0, 1)));
    let bend = range(all.iter().map(|(e, _)| slope(e, 1, 2, 1) / slope(e, 0, 1, 1)));
    // How many times longer than the bound of the theorem the delays are, at each norm.
    let excess = |runs: &Runs| range((0..3).map(|i| time(runs, i, 1) / runs.held[i][1].bound));
    let excesses = range(all.iter().flat_map(|(e, _)| [excess(e).0, excess(e).1]));
    let drift = range(all.iter().map(|(e, _)| excess(e).1 / excess(e).0));
    let cooled = range(all.iter().map(|(e, _)| time(e, 3, 1) / time(e, 0, 1)));
    let square = range(all.iter().map(|(_, s)| time(s, 1, 1) / time(s, 0, 1)));

    let clock = Expected::Near {
        value: (NORMS[2] / NORMS[0]).powi(2),
        within: 0.03,
    };
    let mut findings = Vec::new();
    let mut finding = |name: &str, value: f64, expected: Expected| {
        findings.push(Finding {
            name: name.to_string(),
            value,
            expected,
        });
    };
    finding(
        "cross-entropy: test accuracy when the training set is fitted, largest of the seeds",
        starts.1,
        Expected::AtMost(0.45),
    );
    finding(
        "delay at the norm 48 over the delay at the norm 32, smallest of the seeds",
        growth.0,
        Expected::AtLeast(5e8),
    );
    finding(
        "slope of the logarithm of the delay in the cube of the norm, over the normalized margin on arrival at the norm 48, smallest of the seeds",
        rate(1).0,
        Expected::AtLeast(0.95),
    );
    finding("the same ratio, largest of the seeds", rate(1).1, Expected::AtMost(1.05));
    finding(
        "the same ratio with a test accuracy of 0.8 in place of 0.9, smallest of the seeds",
        rate(0).0,
        Expected::AtLeast(0.95),
    );
    finding(
        "the same ratio with a test accuracy of 0.8, largest of the seeds",
        rate(0).1,
        Expected::AtMost(1.05),
    );
    finding(
        "slope from 40 to 48 over the slope from 32 to 40, smallest of the seeds",
        bend.0,
        Expected::AtLeast(0.95),
    );
    finding("the same ratio, largest of the seeds", bend.1, Expected::AtMost(1.1));
    finding(
        "delay over the lower bound that the theorem gives for it, smallest of the seeds and norms",
        excesses.0,
        Expected::AtLeast(2e8),
    );
    finding("the same ratio, largest of the seeds and norms", excesses.1, Expected::AtMost(5e8));
    finding(
        "the same ratio, largest over smallest of the three norms, largest of the seeds",
        drift.1,
        Expected::AtMost(1.4),
    );
    finding(
        "delay at the norm 48 and the temperature (48/32)³ over the delay at the norm 32, smallest of the seeds",
        cooled.0,
        clock,
    );
    finding("the same ratio, largest of the seeds", cooled.1, clock);
    finding(
        "squared loss: test accuracy when the training set is fitted, largest of the seeds",
        squared_starts.1,
        Expected::AtMost(0.15),
    );
    finding(
        "squared loss: delay at the norm 18 over the delay at the norm 12, largest of the seeds",
        square.1,
        Expected::AtMost(3.0),
    );
    findings
}
