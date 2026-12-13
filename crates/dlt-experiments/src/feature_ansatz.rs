//! The neural feature ansatz of Radhakrishnan, Beaglehole, Pandit and Belkin, measured in a
//! two-layer ReLU network trained by gradient descent on a target that depends on two
//! directions of the input: the Gram matrix of the first layer's weights against the average
//! gradient outer product of the network, from a small and from a unit-scale start.

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

/// The input dimension, the number of hidden units and the number of training points.
const DIMENSION: usize = 10;
const WIDTH: usize = 32;
const SAMPLES: usize = 200;
/// The seed of the training set, and those of the starting weights.
const TASK_SEED: u64 = 1;
const STARTS: [u64; 4] = [101, 102, 103, 104];
/// The two scales of the starting weights, the learning rate and the number of steps.
const SMALL: f64 = 0.1;
const LARGE: f64 = 1.0;
const RATE: f64 = 0.2;
const STEPS: usize = 6000;
/// The share of its starting value that the training loss falls below at the first moment of
/// measurement.
const FIRST_FALL: f64 = 0.01;

pub static EXPERIMENT: Experiment = Experiment {
    id: "neural-feature-ansatz-two-layer",
    title: "Correlation of the first-layer Gram matrix with the average gradient outer product in a two-layer ReLU network, from a small and from a unit-scale start",
    method: "Draws 200 training inputs with 10 independent standard normal coordinates (seed 1) and labels them \
             with the product *x*₁*x*₂ of the first two coordinates. The network is *f*(*x*) = Σ *a*ⱼ \
             relu(*w*ⱼ · *x*) with 32 hidden units and no biases. It starts from independent normal weights, \
             those of the first layer with variance *s*²/10 and those of the second with variance *s*²/32, \
             for a scale *s* of 0.1 or 1 and four seeds (101 to 104), the same four for both scales. It is \
             trained by full-batch gradient descent on half the mean squared error, with learning rate 0.2, \
             for 6000 steps. The neural feature matrix is the Gram matrix *W*ᵀ*W* of the first layer, \
             whose rows are the *w*ⱼ, and the average gradient outer product is the mean over the 200 \
             training inputs of the outer product of the gradient of *f* with respect to the input with \
             itself. Their alignment is the Pearson correlation of their 100 entries, as in the source. It \
             is measured on the untrained network, at the first step at which the training loss is below 1% \
             of its starting value, and after the last step; at the end it is measured again with the \
             starting weights subtracted from the first layer before the Gram matrix is taken, as the \
             source does. Each finding is the mean over the four seeds.",
    file: file!(),
    run,
};

/// The training set: inputs with independent standard normal entries and labels `x₁ x₂`.
pub struct Task {
    pub inputs: Vec<f64>,
    pub labels: Vec<f64>,
}

impl Task {
    pub fn new(seed: u64) -> Task {
        let mut rng = Rng::new(seed);
        let inputs: Vec<f64> = (0..SAMPLES * DIMENSION).map(|_| rng.normal()).collect();
        let labels = inputs.chunks_exact(DIMENSION).map(|x| x[0] * x[1]).collect();
        Task { inputs, labels }
    }
}

/// A network `f(x) = Σ_j a_j relu(w_j · x)` with no biases; `w` holds the rows `w_j`.
#[derive(Clone)]
pub struct Network {
    pub w: Vec<f64>,
    pub a: Vec<f64>,
}

impl Network {
    /// Every weight independent and normal, those of the first layer with variance
    /// `scale² / d`, those of the second with variance `scale² / m`.
    pub fn new(seed: u64, scale: f64) -> Network {
        let mut rng = Rng::new(seed);
        let w = (0..WIDTH * DIMENSION)
            .map(|_| rng.normal() * scale / (DIMENSION as f64).sqrt())
            .collect();
        let a = (0..WIDTH).map(|_| rng.normal() * scale / (WIDTH as f64).sqrt()).collect();
        Network { w, a }
    }

    fn preactivations(&self, x: &[f64], out: &mut [f64]) {
        for (j, row) in self.w.chunks_exact(DIMENSION).enumerate() {
            out[j] = row.iter().zip(x).map(|(w, x)| w * x).sum();
        }
    }

    /// The training loss, half the mean squared error.
    #[cfg(test)]
    fn loss(&self, task: &Task) -> f64 {
        let mut z = vec![0.0; WIDTH];
        let mut total = 0.0;
        for (x, y) in task.inputs.chunks_exact(DIMENSION).zip(&task.labels) {
            self.preactivations(x, &mut z);
            let f: f64 = z.iter().zip(&self.a).map(|(z, a)| a * z.max(0.0)).sum();
            total += (f - y) * (f - y);
        }
        total / (2.0 * SAMPLES as f64)
    }

    /// One step of gradient descent on the training loss. Returns the loss before the step.
    pub fn step(&mut self, task: &Task, rate: f64) -> f64 {
        let mut z = vec![0.0; WIDTH];
        let mut grad_w = vec![0.0; WIDTH * DIMENSION];
        let mut grad_a = vec![0.0; WIDTH];
        let mut loss = 0.0;
        for (x, y) in task.inputs.chunks_exact(DIMENSION).zip(&task.labels) {
            self.preactivations(x, &mut z);
            let f: f64 = z.iter().zip(&self.a).map(|(z, a)| a * z.max(0.0)).sum();
            loss += (f - y) * (f - y) / (2.0 * SAMPLES as f64);
            let r = (f - y) / SAMPLES as f64;
            for j in 0..WIDTH {
                if z[j] > 0.0 {
                    grad_a[j] += r * z[j];
                    let c = r * self.a[j];
                    for (g, x) in grad_w[j * DIMENSION..(j + 1) * DIMENSION].iter_mut().zip(x) {
                        *g += c * x;
                    }
                }
            }
        }
        for (w, g) in self.w.iter_mut().zip(&grad_w) {
            *w -= rate * g;
        }
        for (a, g) in self.a.iter_mut().zip(&grad_a) {
            *a -= rate * g;
        }
        loss
    }

    /// The Gram matrix `Wᵀ W` of the first layer, `d × d`.
    pub fn feature_matrix(&self) -> Vec<f64> {
        gram(&self.w)
    }

    /// The Gram matrix of the change of the first layer since `start`.
    pub fn change_matrix(&self, start: &Network) -> Vec<f64> {
        let change: Vec<f64> = self.w.iter().zip(&start.w).map(|(w, w0)| w - w0).collect();
        gram(&change)
    }

    /// The average over the training inputs of `∇f(x) ∇f(x)ᵀ`, `d × d`.
    pub fn gradient_outer_product(&self, task: &Task) -> Vec<f64> {
        let mut z = vec![0.0; WIDTH];
        let mut gradient = [0.0; DIMENSION];
        let mut g = vec![0.0; DIMENSION * DIMENSION];
        for x in task.inputs.chunks_exact(DIMENSION) {
            self.preactivations(x, &mut z);
            gradient.iter_mut().for_each(|v| *v = 0.0);
            let units = z.iter().zip(&self.a).zip(self.w.chunks_exact(DIMENSION));
            for ((_, &a), row) in units.filter(|((z, _), _)| **z > 0.0) {
                for (v, w) in gradient.iter_mut().zip(row) {
                    *v += a * w;
                }
            }
            for p in 0..DIMENSION {
                for q in 0..DIMENSION {
                    g[p * DIMENSION + q] += gradient[p] * gradient[q] / SAMPLES as f64;
                }
            }
        }
        g
    }
}

/// The Gram matrix `Wᵀ W` of the rows of `w`, `d × d`.
fn gram(w: &[f64]) -> Vec<f64> {
    let mut g = vec![0.0; DIMENSION * DIMENSION];
    for row in w.chunks_exact(DIMENSION) {
        for p in 0..DIMENSION {
            for q in 0..DIMENSION {
                g[p * DIMENSION + q] += row[p] * row[q];
            }
        }
    }
    g
}

/// The Pearson correlation of the entries of two matrices.
pub fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let ma = a.iter().sum::<f64>() / a.len() as f64;
    let mb = b.iter().sum::<f64>() / b.len() as f64;
    let ca: Vec<f64> = a.iter().map(|a| a - ma).collect();
    let cb: Vec<f64> = b.iter().map(|b| b - mb).collect();
    cosine(&ca, &cb)
}

/// The cosine of the angle between two matrices, as vectors.
pub fn cosine(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(a, b)| a * b).sum();
    let na: f64 = a.iter().map(|a| a * a).sum::<f64>().sqrt();
    let nb: f64 = b.iter().map(|b| b * b).sum::<f64>().sqrt();
    dot / (na * nb)
}

/// The correlations that one training run gives, each the Pearson correlation of the entries of
/// a Gram matrix of the first layer with those of the average gradient outer product.
pub struct Run {
    /// Of the untrained network.
    pub untrained: f64,
    /// When the training loss first falls below `FIRST_FALL` of its starting value.
    pub first: f64,
    /// After `STEPS` steps.
    pub last: f64,
    /// After `STEPS` steps, with the starting weights subtracted from the first layer.
    pub last_change: f64,
}

pub fn train(task: &Task, start_seed: u64, scale: f64) -> Run {
    let start = Network::new(start_seed, scale);
    let correlation = |net: &Network| pearson(&net.feature_matrix(), &net.gradient_outer_product(task));
    let untrained = correlation(&start);
    let mut net = start.clone();
    let mut first = None;
    let mut starting_loss = None;
    for _ in 0..STEPS {
        let before = net.clone();
        let loss = net.step(task, RATE);
        let starting = *starting_loss.get_or_insert(loss);
        if first.is_none() && loss < FIRST_FALL * starting {
            first = Some(correlation(&before));
        }
    }
    Run {
        untrained,
        first: first.expect("the training loss never fell below its threshold"),
        last: correlation(&net),
        last_change: pearson(&net.change_matrix(&start), &net.gradient_outer_product(task)),
    }
}

fn mean(runs: &[Run], pick: fn(&Run) -> f64) -> f64 {
    runs.iter().map(pick).sum::<f64>() / runs.len() as f64
}

fn run() -> Vec<Finding> {
    let task = Task::new(TASK_SEED);
    let small: Vec<Run> = STARTS.iter().map(|&s| train(&task, s, SMALL)).collect();
    let large: Vec<Run> = STARTS.iter().map(|&s| train(&task, s, LARGE)).collect();
    let small_first = mean(&small, |r| r.first);
    let small_last = mean(&small, |r| r.last);
    vec![
        Finding {
            name: "start of scale 0.1: correlation when the training loss first falls below 1% of its start".into(),
            value: small_first,
            expected: Expected::AtLeast(0.9),
        },
        Finding {
            name: "start of scale 0.1: fall of the correlation from that moment to the end of training".into(),
            value: small_first - small_last,
            expected: Expected::AtLeast(0.03),
        },
        Finding {
            name: "start of scale 0.1: correlation at the end of training, starting weights subtracted".into(),
            value: mean(&small, |r| r.last_change),
            expected: Expected::AtLeast(0.8),
        },
        Finding {
            name: "start of scale 1: correlation at the end of training".into(),
            value: mean(&large, |r| r.last),
            expected: Expected::AtMost(0.75),
        },
        Finding {
            name: "start of scale 1: correlation at the end of training, starting weights subtracted".into(),
            value: mean(&large, |r| r.last_change),
            expected: Expected::AtMost(0.75),
        },
        Finding {
            name: "untrained network: correlation".into(),
            value: mean(&small, |r| r.untrained),
            expected: Expected::AtLeast(0.4),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_follows_the_gradient_of_the_loss() {
        let task = Task::new(TASK_SEED);
        let net = Network::new(7, LARGE);
        let mut stepped = net.clone();
        let rate = 1e-3;
        stepped.step(&task, rate);
        let h = 1e-6;
        for k in [0, 13, 57] {
            let mut plus = net.clone();
            let mut minus = net.clone();
            plus.w[k] += h;
            minus.w[k] -= h;
            let derivative = (plus.loss(&task) - minus.loss(&task)) / (2.0 * h);
            let moved = (net.w[k] - stepped.w[k]) / rate;
            assert!((derivative - moved).abs() < 1e-6 * (1.0 + derivative.abs()), "{derivative} {moved}");
        }
        for j in [0, 31] {
            let mut plus = net.clone();
            let mut minus = net.clone();
            plus.a[j] += h;
            minus.a[j] -= h;
            let derivative = (plus.loss(&task) - minus.loss(&task)) / (2.0 * h);
            let moved = (net.a[j] - stepped.a[j]) / rate;
            assert!((derivative - moved).abs() < 1e-6 * (1.0 + derivative.abs()), "{derivative} {moved}");
        }
    }

    #[test]
    fn the_gradient_outer_product_of_one_active_unit_is_its_weight_squared() {
        // With one unit whose weight is the first coordinate, the gradient is `a e₁` on the
        // inputs where `x₁ > 0` and zero elsewhere.
        let task = Task::new(TASK_SEED);
        let mut net = Network {
            w: vec![0.0; WIDTH * DIMENSION],
            a: vec![0.0; WIDTH],
        };
        net.w[0] = 1.0;
        net.a[0] = 2.0;
        let active = task.inputs.chunks_exact(DIMENSION).filter(|x| x[0] > 0.0).count();
        let g = net.gradient_outer_product(&task);
        assert!((g[0] - 4.0 * active as f64 / SAMPLES as f64).abs() < 1e-12);
        assert!(g.iter().skip(1).all(|&v| v == 0.0));
    }

    #[test]
    fn the_correlation_is_one_for_a_matrix_and_its_positive_affine_image() {
        let a: Vec<f64> = (0..DIMENSION * DIMENSION).map(|k| ((k * 7) % 11) as f64).collect();
        let b: Vec<f64> = a.iter().map(|v| 3.0 * v - 2.0).collect();
        assert!((pearson(&a, &b) - 1.0).abs() < 1e-12);
    }
}
