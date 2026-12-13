//! Gradient descent on the population loss of a two-layer ReLU network with a unit readout,
//! fitted to a target of the same kind with orthonormal weights, as in the experiments of Safran
//! and Shamir: how often it ends at a spurious local minimum, at the target's width and wider.

use std::f64::consts::PI;

use dlt_figures::linalg::cholesky;
use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

/// The number of target units, which is also the input dimension; the target's weight vectors
/// are the standard basis vectors.
const TARGET: usize = 10;

/// The widths of the network that are trained, the starts for each, the step size, the
/// tolerance on the gradient of each unit and the limit on the number of steps.
const WIDTHS: [usize; 3] = [10, 11, 12];
const STARTS: u64 = 40;
const FIRST_SEED: u64 = 1000;
const RATE: f64 = 0.1;
const TOLERANCE: f64 = 1e-6;
const LIMIT: usize = 30_000;

pub static EXPERIMENT: Experiment = Experiment {
    id: "spurious-minima-two-layer-relu",
    title: "Spurious local minima that gradient descent reaches on a two-layer ReLU network fitted to a target of 10 orthonormal units, at widths 10, 11 and 12",
    method: "The inputs are standard Gaussian in dimension 10, and the target is a sum of 10 ReLU units whose \
             weight vectors are the standard basis vectors. The network is a sum of *m* ReLU units with \
             trainable weight vectors and no other parameters, for *m* = 10, 11 and 12. The loss is half the \
             expected squared difference between the network and the target, computed exactly from the \
             closed form of the expected product of two ReLU units (Cho and Saul), with the gradient in the \
             closed form of the source (its Eq. (8)). For each width, 40 starts (seeds 1000 to 1039) draw \
             every weight independent normal with variance 1/10, the source's Xavier initialization, and run \
             gradient descent with step size 0.1, as in the source. A run is counted as reaching a global \
             minimum when its loss falls below 0.001, the source's threshold; the loss is computed every 50 \
             steps and is checked never to rise, so a run below the threshold cannot end above it. A run \
             is counted as ending at a spurious point when the gradient with respect to every unit's \
             weight vector has norm below 10⁻⁶ while the loss is above 0.001. There, the Hessian is \
             computed by central differences of the gradient with step 10⁻⁵, and its smallest eigenvalue \
             is found to within 10⁻⁶ by bisection on whether the shifted Hessian has a Cholesky factor. A \
             run that does neither within 30000 steps is undecided.",
    file: file!(),
    run,
};

/// `E[relu(w·x) relu(v·x)]` for standard Gaussian `x`, from the norms and the inner product.
fn kernel(nw: f64, nv: f64, dot: f64) -> f64 {
    let cos = (dot / (nw * nv)).clamp(-1.0, 1.0);
    let theta = cos.acos();
    nw * nv / (2.0 * PI) * (theta.sin() + (PI - theta) * cos)
}

/// A network of `m` units: `w` holds their weight vectors, one after the other.
pub struct Network {
    pub w: Vec<f64>,
    pub width: usize,
}

impl Network {
    /// Every weight independent normal with variance `1/d`, as in the source.
    pub fn new(width: usize, seed: u64) -> Network {
        let mut rng = Rng::new(seed);
        let w = (0..width * TARGET).map(|_| rng.normal() / (TARGET as f64).sqrt()).collect();
        Network { w, width }
    }

    fn row(&self, i: usize) -> &[f64] {
        &self.w[i * TARGET..(i + 1) * TARGET]
    }

    /// Half the expected squared difference between the network and the target.
    pub fn loss(&self) -> f64 {
        let norms: Vec<f64> = (0..self.width).map(|i| norm(self.row(i))).collect();
        let mut total = 0.0;
        for i in 0..self.width {
            for j in 0..self.width {
                total += 0.5 * kernel(norms[i], norms[j], dot(self.row(i), self.row(j)));
            }
            for j in 0..TARGET {
                total -= kernel(norms[i], 1.0, self.row(i)[j]);
            }
        }
        // The target against itself: `f(e_i, e_i) = 1/2` and, for `i ≠ j`, `f(e_i, e_j) = 1/(2π)`.
        let q = TARGET as f64;
        total + 0.5 * (q * 0.5 + q * (q - 1.0) / (2.0 * PI))
    }

    /// The gradient of the loss, in the closed form of the source's Eq. (8).
    pub fn gradient(&self) -> Vec<f64> {
        let norms: Vec<f64> = (0..self.width).map(|i| norm(self.row(i))).collect();
        let mut grad = vec![0.0; self.w.len()];
        for i in 0..self.width {
            let wi = self.row(i);
            let gi = &mut grad[i * TARGET..(i + 1) * TARGET];
            for (g, w) in gi.iter_mut().zip(wi) {
                *g += 0.5 * w;
            }
            // `g(w, v) = (|v| sin θ w/|w| + (π − θ) v) / 2π`.
            let mut add = |v: &[f64], nv: f64, sign: f64| {
                let cos = (dot(wi, v) / (norms[i] * nv)).clamp(-1.0, 1.0);
                let theta = cos.acos();
                let a = sign * nv * theta.sin() / (2.0 * PI * norms[i]);
                let b = sign * (PI - theta) / (2.0 * PI);
                for ((g, w), v) in gi.iter_mut().zip(wi).zip(v) {
                    *g += a * w + b * v;
                }
            };
            let others = self.w.chunks_exact(TARGET).zip(&norms).enumerate();
            for (_, (wj, &nj)) in others.filter(|(j, _)| *j != i) {
                add(wj, nj, 1.0);
            }
            let mut unit = [0.0; TARGET];
            for j in 0..TARGET {
                unit[j] = 1.0;
                add(&unit, 1.0, -1.0);
                unit[j] = 0.0;
            }
        }
        grad
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

/// The loss below which a run counts as having found a global minimum, as in the source.
const GLOBAL: f64 = 1e-3;
/// How often the loss is computed during a run.
const EVERY: usize = 50;

/// Where a run of gradient descent ends.
pub enum End {
    /// The loss fell below `GLOBAL`. Gradient descent at this step size does not increase the
    /// loss, which is checked, so the run cannot end above it.
    Global,
    /// The gradient of every unit fell below the tolerance with the loss above `GLOBAL`.
    Spurious(Network),
    /// Neither, within the limit on the number of steps.
    Undecided,
}

pub fn descend(width: usize, seed: u64, rate: f64, limit: usize, tolerance: f64) -> (End, usize) {
    let mut net = Network::new(width, seed);
    let mut last = f64::INFINITY;
    for step in 0..limit {
        if step % EVERY == 0 {
            let loss = net.loss();
            assert!(loss <= last + 1e-12, "the loss rose from {last} to {loss}");
            last = loss;
            if loss < GLOBAL {
                return (End::Global, step);
            }
        }
        let grad = net.gradient();
        let largest = grad.chunks_exact(TARGET).map(norm).fold(0.0, f64::max);
        if largest < tolerance {
            return (End::Spurious(net), step);
        }
        for (w, g) in net.w.iter_mut().zip(&grad) {
            *w -= rate * g;
        }
    }
    (End::Undecided, limit)
}

/// The Hessian of the loss, by central differences of the gradient, made symmetric.
pub fn hessian(net: &Network) -> Vec<f64> {
    let size = net.w.len();
    let h = 1e-5;
    let mut out = vec![0.0; size * size];
    let mut moved = Network {
        w: net.w.clone(),
        width: net.width,
    };
    for k in 0..size {
        moved.w[k] = net.w[k] + h;
        let plus = moved.gradient();
        moved.w[k] = net.w[k] - h;
        let minus = moved.gradient();
        moved.w[k] = net.w[k];
        for l in 0..size {
            out[k * size + l] = (plus[l] - minus[l]) / (2.0 * h);
        }
    }
    for k in 0..size {
        for l in 0..k {
            let mean = 0.5 * (out[k * size + l] + out[l * size + k]);
            out[k * size + l] = mean;
            out[l * size + k] = mean;
        }
    }
    out
}

/// The smallest eigenvalue of a symmetric matrix, to within `1e-6`, by bisection on whether the
/// matrix less a multiple of the identity has a Cholesky factor.
pub fn smallest_eigenvalue(matrix: &[f64], size: usize) -> f64 {
    let definite = |shift: f64| {
        let mut a = matrix.to_vec();
        for k in 0..size {
            a[k * size + k] -= shift;
        }
        cholesky(&mut a, size)
    };
    // Every eigenvalue lies within the largest absolute row sum of zero.
    let bound = (0..size)
        .map(|k| matrix[k * size..(k + 1) * size].iter().map(|v| v.abs()).sum::<f64>())
        .fold(0.0, f64::max);
    let (mut low, mut high) = (-bound - 1.0, bound + 1.0);
    while high - low > 1e-6 {
        let middle = 0.5 * (low + high);
        if definite(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// What the runs at one width found: how many ended at a spurious point, how many were left
/// undecided, and at the spurious points the losses and the smallest eigenvalues of the
/// Hessian.
struct Tally {
    spurious: usize,
    undecided: usize,
    losses: Vec<f64>,
    curvatures: Vec<f64>,
}

fn tally(width: usize) -> Tally {
    let mut out = Tally {
        spurious: 0,
        undecided: 0,
        losses: Vec::new(),
        curvatures: Vec::new(),
    };
    for seed in FIRST_SEED..FIRST_SEED + STARTS {
        match descend(width, seed, RATE, LIMIT, TOLERANCE).0 {
            End::Global => {}
            End::Spurious(net) => {
                out.spurious += 1;
                out.losses.push(net.loss());
                out.curvatures.push(smallest_eigenvalue(&hessian(&net), net.w.len()));
            }
            End::Undecided => out.undecided += 1,
        }
    }
    out
}

fn run() -> Vec<Finding> {
    let tallies: Vec<Tally> = WIDTHS.iter().map(|&w| tally(w)).collect();
    let equal = &tallies[0];
    let lowest = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    vec![
        Finding {
            name: "width 10: share of the starts that end at a spurious point".into(),
            value: equal.spurious as f64 / STARTS as f64,
            expected: Expected::Near {
                value: 0.346,
                within: 0.15,
            },
        },
        Finding {
            name: "width 10: smallest eigenvalue of the Hessian at those points, the least over them".into(),
            value: lowest(&equal.curvatures),
            expected: Expected::AtLeast(0.01),
        },
        Finding {
            name: "width 10: loss at those points, the largest over them".into(),
            value: highest(&equal.losses),
            expected: Expected::Near {
                value: 0.0187,
                within: 0.0005,
            },
        },
        Finding {
            name: "width 10: loss at those points, the smallest over them".into(),
            value: lowest(&equal.losses),
            expected: Expected::Near {
                value: 0.0187,
                within: 0.0005,
            },
        },
        Finding {
            name: "width 11: starts that end at a spurious point".into(),
            value: tallies[1].spurious as f64,
            expected: Expected::AtMost(0.0),
        },
        Finding {
            name: "width 12: starts that end at a spurious point".into(),
            value: tallies[2].spurious as f64,
            expected: Expected::AtMost(0.0),
        },
        Finding {
            name: "runs that neither reach a loss of 0.001 nor stop at a point of negligible gradient, at the three widths".into(),
            value: tallies.iter().map(|t| t.undecided).sum::<usize>() as f64,
            expected: Expected::AtMost(0.0),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_target_itself_has_zero_loss_and_zero_gradient() {
        let mut net = Network {
            w: vec![0.0; TARGET * TARGET],
            width: TARGET,
        };
        for i in 0..TARGET {
            net.w[i * TARGET + i] = 1.0;
        }
        assert!(net.loss().abs() < 1e-12, "{}", net.loss());
        assert!(net.gradient().iter().all(|g| g.abs() < 1e-12));
    }

    #[test]
    fn the_gradient_is_that_of_the_loss() {
        let net = Network::new(12, 5);
        let grad = net.gradient();
        let h = 1e-6;
        for k in [0, 17, 64, 119] {
            let mut moved = Network {
                w: net.w.clone(),
                width: net.width,
            };
            moved.w[k] += h;
            let plus = moved.loss();
            moved.w[k] -= 2.0 * h;
            let minus = moved.loss();
            let derivative = (plus - minus) / (2.0 * h);
            assert!((derivative - grad[k]).abs() < 1e-7, "{derivative} {}", grad[k]);
        }
    }

    #[test]
    fn the_smallest_eigenvalue_of_a_rotated_diagonal_matrix() {
        // The matrix with eigenvalues 3 and -0.5 along (1, 1) and (1, -1).
        let m = [1.25, 1.75, 1.75, 1.25];
        assert!((smallest_eigenvalue(&m, 2) + 0.5).abs() < 1e-5);
    }

    #[test]
    #[ignore]
    fn print() {
        for &width in &[10usize, 11, 12] {
            let start = std::time::Instant::now();
            let (mut global, mut undecided) = (0, 0);
            let mut steps = Vec::new();
            let mut found = Vec::new();
            for seed in 0..40u64 {
                let (end, s) = descend(width, 1000 + seed, 0.1, 30_000, 1e-6);
                steps.push(s);
                match end {
                    End::Global => global += 1,
                    End::Spurious(net) => {
                        let h = hessian(&net);
                        found.push((net.loss(), smallest_eigenvalue(&h, net.w.len())));
                    }
                    End::Undecided => undecided += 1,
                }
            }
            steps.sort();
            println!(
                "width {width}: global {global} spurious {} undecided {undecided} | steps median {} max {} | {:?} | {:.2?}",
                found.len(),
                steps[steps.len() / 2],
                steps[steps.len() - 1],
                found,
                start.elapsed()
            );
        }
    }
}
