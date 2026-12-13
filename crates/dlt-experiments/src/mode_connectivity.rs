//! Linear mode connectivity modulo permutation, after Entezari, Sedghi, Saukh and Neyshabur:
//! pairs of one-hidden-layer ReLU networks trained by stochastic gradient descent from different
//! seeds, and the loss barrier on the straight line between them, before and after the hidden
//! units of one are matched to those of the other.

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

/// The input dimension, the number of target units and the numbers of training and test points.
const DIMENSION: usize = 8;
const TEACHER: usize = 4;
const TRAIN: usize = 1000;
const TEST: usize = 2000;
/// The seed of the task, the widths, the number of pairs at each width, and the training.
const TASK_SEED: u64 = 7;
const WIDTHS: [usize; 4] = [4, 16, 64, 256];
const PAIRS: u64 = 4;
const RATE: f64 = 0.2;
const BATCH: usize = 32;
const EPOCHS: usize = 40;

pub static EXPERIMENT: Experiment = Experiment {
    id: "linear-mode-connectivity-modulo-permutation",
    title: "Loss barrier between two one-hidden-layer ReLU networks trained by SGD from different seeds, before and after their hidden units are matched, at widths 4 to 256",
    method: "Inputs have 8 independent standard normal coordinates, and the target is the sum of 4 ReLU units \
             whose weight vectors are drawn uniformly on the unit sphere (seed 7); 1000 training and 2000 \
             test points are drawn. The network is *f*(*x*) = *c* + Σⱼ *a*ⱼ relu(*w*ⱼ · *x* / √8 + *b*ⱼ) / √*m*, \
             with *m* hidden units, in the parametrization of the neural tangent kernel: every *w*ⱼ and *a*ⱼ \
             starts standard normal, and *b*ⱼ and *c* start at zero. For *m* = 4, 16, 64 and 256, four \
             pairs of networks are trained, each network from its own starting seed and with its own order \
             of minibatches, by stochastic gradient descent on half the squared error, with learning rate 0.2 \
             and minibatches of 32 drawn without replacement, for 40 passes over the training set. The \
             barrier between two networks is the largest excess, over 21 evenly spaced points of the \
             straight line between their parameters, of the test loss over the straight line between the \
             test losses of the two ends. It is measured as the networks are, and again after the hidden \
             units of the second are reordered to match those of the first: the order that maximizes the \
             sum over units of the inner products of their incoming weights, biases and outgoing weights, \
             found exactly by the Hungarian algorithm. Each number is the mean over the four pairs.",
    file: file!(),
    run,
};

/// A data set: inputs, row after row, and labels.
pub struct Data {
    pub inputs: Vec<f64>,
    pub labels: Vec<f64>,
}

/// The training and the test set, labelled by a sum of `TEACHER` ReLU units with independent
/// unit-norm weight vectors.
pub fn task(seed: u64) -> (Data, Data) {
    let mut rng = Rng::new(seed);
    let mut teacher = vec![0.0; TEACHER * DIMENSION];
    for row in teacher.chunks_exact_mut(DIMENSION) {
        rng.sphere(row, 1.0);
    }
    let mut draw = |size: usize| {
        let inputs: Vec<f64> = (0..size * DIMENSION).map(|_| rng.normal()).collect();
        let labels = inputs
            .chunks_exact(DIMENSION)
            .map(|x| teacher.chunks_exact(DIMENSION).map(|v| dot(v, x).max(0.0)).sum())
            .collect();
        Data { inputs, labels }
    };
    let train = draw(TRAIN);
    let test = draw(TEST);
    (train, test)
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// `f(x) = c + out · Σ_j a_j relu(w_j · x / √d + b_j)`, with `out = 1/√m` in the parametrization
/// of the neural tangent kernel, in which one learning rate suits every width, and `out = 1/m` in
/// the mean-field parametrization, whose learning rate grows with the width.
#[derive(Clone)]
pub struct Network {
    pub w: Vec<f64>,
    pub b: Vec<f64>,
    pub a: Vec<f64>,
    pub c: f64,
    /// The factor on the output of the hidden layer: `1/√m`, or `1/m` in the mean-field
    /// parametrization.
    pub out: f64,
}

impl Network {
    pub fn new(width: usize, seed: u64) -> Network {
        let mut rng = Rng::new(seed);
        let w = (0..width * DIMENSION).map(|_| rng.normal()).collect();
        let a = (0..width).map(|_| rng.normal()).collect();
        Network {
            w,
            b: vec![0.0; width],
            a,
            c: 0.0,
            out: 1.0 / (width as f64).sqrt(),
        }
    }

    /// The same start in the mean-field parametrization, with the output divided by `m`.
    pub fn new_mean_field(width: usize, seed: u64) -> Network {
        let mut net = Network::new(width, seed);
        net.out = 1.0 / width as f64;
        net
    }

    fn width(&self) -> usize {
        self.a.len()
    }

    pub fn output(&self, x: &[f64]) -> f64 {
        let (input, output) = (scales(self.width()).0, self.out);
        let mut f = 0.0;
        for (j, row) in self.w.chunks_exact(DIMENSION).enumerate() {
            f += self.a[j] * (input * dot(row, x) + self.b[j]).max(0.0);
        }
        self.c + output * f
    }

    /// Half the mean squared error on a data set.
    pub fn loss(&self, data: &Data) -> f64 {
        let total: f64 = data
            .inputs
            .chunks_exact(DIMENSION)
            .zip(&data.labels)
            .map(|(x, y)| (self.output(x) - y).powi(2))
            .sum();
        total / (2.0 * data.labels.len() as f64)
    }

    /// Stochastic gradient descent on half the squared error, with minibatches drawn without
    /// replacement in a random order each epoch.
    pub fn train(&mut self, data: &Data, seed: u64, rate: f64, batch: usize, epochs: usize) {
        let mut rng = Rng::new(seed);
        let width = self.width();
        let (input, output) = (scales(width).0, self.out);
        let mut order: Vec<usize> = (0..data.labels.len()).collect();
        let mut z = vec![0.0; width];
        let (mut gw, mut gb, mut ga) = (vec![0.0; width * DIMENSION], vec![0.0; width], vec![0.0; width]);
        for _ in 0..epochs {
            for k in (1..order.len()).rev() {
                let j = (rng.uniform() * (k + 1) as f64) as usize;
                order.swap(k, j.min(k));
            }
            for chunk in order.chunks(batch) {
                gw.iter_mut().for_each(|v| *v = 0.0);
                gb.iter_mut().for_each(|v| *v = 0.0);
                ga.iter_mut().for_each(|v| *v = 0.0);
                let mut gc = 0.0;
                for &p in chunk {
                    let x = &data.inputs[p * DIMENSION..(p + 1) * DIMENSION];
                    let mut f = 0.0;
                    for (j, row) in self.w.chunks_exact(DIMENSION).enumerate() {
                        z[j] = input * dot(row, x) + self.b[j];
                        f += self.a[j] * z[j].max(0.0);
                    }
                    let r = (self.c + output * f - data.labels[p]) / chunk.len() as f64;
                    gc += r;
                    for j in 0..width {
                        if z[j] > 0.0 {
                            ga[j] += r * output * z[j];
                            let s = r * output * self.a[j];
                            gb[j] += s;
                            for (g, x) in gw[j * DIMENSION..(j + 1) * DIMENSION].iter_mut().zip(x) {
                                *g += s * input * x;
                            }
                        }
                    }
                }
                for (v, g) in self.w.iter_mut().zip(&gw) {
                    *v -= rate * g;
                }
                for (v, g) in self.b.iter_mut().zip(&gb) {
                    *v -= rate * g;
                }
                for (v, g) in self.a.iter_mut().zip(&ga) {
                    *v -= rate * g;
                }
                // The output bias is not scaled by the width: its rate is the same in both
                // parametrizations when the rate of the rest is scaled to keep the function
                // moving at one speed, `rate · m · out²`, which is `rate` with `out = 1/√m`.
                self.c -= rate * self.out * self.out * width as f64 * gc;
            }
        }
    }

    /// The network with its hidden units reordered: unit `j` of the result is unit
    /// `order[j]` of this one. It computes the same function.
    pub fn permuted(&self, order: &[usize]) -> Network {
        let mut out = self.clone();
        for (j, &k) in order.iter().enumerate() {
            out.w[j * DIMENSION..(j + 1) * DIMENSION].copy_from_slice(&self.w[k * DIMENSION..(k + 1) * DIMENSION]);
            out.b[j] = self.b[k];
            out.a[j] = self.a[k];
        }
        out
    }

    /// The point `t` of the way from `self` to `other` on the straight line.
    pub fn between(&self, other: &Network, t: f64) -> Network {
        let mix = |p: &[f64], q: &[f64]| p.iter().zip(q).map(|(p, q)| (1.0 - t) * p + t * q).collect();
        Network {
            w: mix(&self.w, &other.w),
            b: mix(&self.b, &other.b),
            a: mix(&self.a, &other.a),
            c: (1.0 - t) * self.c + t * other.c,
            out: self.out,
        }
    }
}

/// The factors on the input of the hidden units and on the output: `1/√d` and `1/√m`.
fn scales(width: usize) -> (f64, f64) {
    (1.0 / (DIMENSION as f64).sqrt(), 1.0 / (width as f64).sqrt())
}

/// The loss barrier of Entezari et al.: the largest amount by which the loss on the straight
/// line exceeds the straight line between the losses of the two ends, over 21 evenly spaced
/// points.
pub fn barrier(p: &Network, q: &Network, data: &Data) -> f64 {
    let (lp, lq) = (p.loss(data), q.loss(data));
    (0..=20)
        .map(|k| {
            let t = k as f64 / 20.0;
            p.between(q, t).loss(data) - ((1.0 - t) * lp + t * lq)
        })
        .fold(0.0, f64::max)
}

/// The order of the hidden units of `q` that best matches those of `p`: the permutation that
/// maximizes the sum over units of the inner products of their incoming weights, biases and
/// outgoing weights, found exactly by the Hungarian algorithm.
pub fn matching(p: &Network, q: &Network) -> Vec<usize> {
    let m = p.width();
    let mut cost = vec![0.0; m * m];
    for i in 0..m {
        for j in 0..m {
            let similarity =
                dot(&p.w[i * DIMENSION..(i + 1) * DIMENSION], &q.w[j * DIMENSION..(j + 1) * DIMENSION]) + p.b[i] * q.b[j] + p.a[i] * q.a[j];
            cost[i * m + j] = -similarity;
        }
    }
    hungarian(&cost, m)
}

/// The assignment of a column to each row that minimizes the total cost of a square matrix, by
/// the Hungarian algorithm with potentials, in `O(m³)`.
pub fn hungarian(cost: &[f64], m: usize) -> Vec<usize> {
    assert!(cost.iter().all(|c| c.is_finite()), "the costs must be finite");
    // Rows and columns are numbered from 1; column 0 is a sentinel.
    let mut u = vec![0.0; m + 1];
    let mut v = vec![0.0; m + 1];
    let mut row_of = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];
    for i in 1..=m {
        row_of[0] = i;
        let mut column = 0;
        let mut least = vec![f64::INFINITY; m + 1];
        let mut used = vec![false; m + 1];
        loop {
            used[column] = true;
            let row = row_of[column];
            let mut delta = f64::INFINITY;
            let mut next = 0;
            for j in 1..=m {
                if !used[j] {
                    let reduced = cost[(row - 1) * m + (j - 1)] - u[row] - v[j];
                    if reduced < least[j] {
                        least[j] = reduced;
                        way[j] = column;
                    }
                    if least[j] < delta {
                        delta = least[j];
                        next = j;
                    }
                }
            }
            for j in 0..=m {
                if used[j] {
                    u[row_of[j]] += delta;
                    v[j] -= delta;
                } else {
                    least[j] -= delta;
                }
            }
            column = next;
            if row_of[column] == 0 {
                break;
            }
        }
        loop {
            let previous = way[column];
            row_of[column] = row_of[previous];
            column = previous;
            if column == 0 {
                break;
            }
        }
    }
    let mut assignment = vec![0; m];
    for j in 1..=m {
        assignment[row_of[j] - 1] = j - 1;
    }
    assignment
}

/// The mean over the pairs at one width of the barrier on the test set before and after the
/// matching, and of the test loss of the trained networks.
pub struct Measured {
    pub before: f64,
    pub after: f64,
    pub loss: f64,
}

pub fn measure(width: usize, train: &Data, test: &Data) -> Measured {
    let mut out = Measured {
        before: 0.0,
        after: 0.0,
        loss: 0.0,
    };
    for pair in 0..PAIRS {
        let mut p = Network::new(width, 100 + 2 * pair);
        let mut q = Network::new(width, 101 + 2 * pair);
        p.train(train, 200 + 2 * pair, RATE, BATCH, EPOCHS);
        q.train(train, 201 + 2 * pair, RATE, BATCH, EPOCHS);
        let aligned = q.permuted(&matching(&p, &q));
        out.before += barrier(&p, &q, test) / PAIRS as f64;
        out.after += barrier(&p, &aligned, test) / PAIRS as f64;
        out.loss += 0.5 * (p.loss(test) + q.loss(test)) / PAIRS as f64;
    }
    out
}

fn run() -> Vec<Finding> {
    let (train, test) = task(TASK_SEED);
    let m: Vec<Measured> = WIDTHS.iter().map(|&w| measure(w, &train, &test)).collect();
    let (narrow, middle, wide) = (&m[0], &m[1], &m[3]);
    vec![
        Finding {
            name: "width 256: barrier without matching".into(),
            value: wide.before,
            expected: Expected::AtLeast(0.15),
        },
        Finding {
            name: "width 256: barrier after matching".into(),
            value: wide.after,
            expected: Expected::AtMost(0.005),
        },
        Finding {
            name: "width 256: barrier after matching as a share of the barrier without".into(),
            value: wide.after / wide.before,
            expected: Expected::AtMost(0.05),
        },
        Finding {
            name: "width 256 against width 16: ratio of the barriers after matching".into(),
            value: wide.after / middle.after,
            expected: Expected::AtMost(0.5),
        },
        Finding {
            name: "width 4, the target's: barrier after matching".into(),
            value: narrow.after,
            expected: Expected::AtLeast(0.05),
        },
        Finding {
            name: "width 256: test loss of the trained networks".into(),
            value: wide.loss,
            expected: Expected::AtMost(0.05),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hungarian_algorithm_finds_the_cheapest_assignment() {
        let mut rng = Rng::new(3);
        let m = 6;
        let cost: Vec<f64> = (0..m * m).map(|_| rng.normal()).collect();
        let total = |a: &[usize]| a.iter().enumerate().map(|(i, &j)| cost[i * m + j]).sum::<f64>();
        let found = total(&hungarian(&cost, m));
        // Every permutation of six, by Heap's algorithm.
        let mut a: Vec<usize> = (0..m).collect();
        let mut c = vec![0; m];
        let mut best = total(&a);
        let mut i = 0;
        while i < m {
            if c[i] < i {
                if i % 2 == 0 {
                    a.swap(0, i)
                } else {
                    a.swap(c[i], i)
                }
                best = best.min(total(&a));
                c[i] += 1;
                i = 0;
            } else {
                c[i] = 0;
                i += 1;
            }
        }
        assert!((found - best).abs() < 1e-12, "{found} {best}");
    }

    #[test]
    fn a_permuted_network_computes_the_same_function_and_matches_back() {
        let (train, _) = task(TASK_SEED);
        let p = Network::new(16, 9);
        let order: Vec<usize> = (0..16).map(|j| (j * 5 + 3) % 16).collect();
        let q = p.permuted(&order);
        assert!((p.loss(&train) - q.loss(&train)).abs() < 1e-12);
        let back = q.permuted(&matching(&p, &q));
        assert!(back.w.iter().zip(&p.w).all(|(x, y)| x == y));
        assert!(barrier(&p, &back, &train).abs() < 1e-12);
    }

    #[test]
    fn a_full_batch_step_follows_the_gradient_of_the_loss() {
        let (train, _) = task(TASK_SEED);
        let net = Network::new(8, 11);
        let mut stepped = net.clone();
        let rate = 1e-4;
        stepped.train(&train, 0, rate, TRAIN, 1);
        let h = 1e-6;
        let check = |moved: f64, plus: Network, minus: Network| {
            let derivative = (plus.loss(&train) - minus.loss(&train)) / (2.0 * h);
            assert!((derivative - moved).abs() < 1e-5 * (1.0 + derivative.abs()), "{derivative} {moved}");
        };
        for k in [0, 21, 63] {
            let (mut plus, mut minus) = (net.clone(), net.clone());
            plus.w[k] += h;
            minus.w[k] -= h;
            check((net.w[k] - stepped.w[k]) / rate, plus, minus);
        }
        for j in [0, 7] {
            let (mut plus, mut minus) = (net.clone(), net.clone());
            plus.a[j] += h;
            minus.a[j] -= h;
            check((net.a[j] - stepped.a[j]) / rate, plus, minus);
            let (mut plus, mut minus) = (net.clone(), net.clone());
            plus.b[j] += h;
            minus.b[j] -= h;
            check((net.b[j] - stepped.b[j]) / rate, plus, minus);
        }
    }
}
