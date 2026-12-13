//! Linear mode connectivity modulo permutation in the mean-field parametrization: the networks,
//! the task and the barrier of `mode_connectivity`, with the output divided by the width instead
//! of its square root, so that the first-layer weights move by about their own norm in training.

use crate::mode_connectivity::{Data, Network, barrier, matching, task};
use crate::{Expected, Experiment, Finding};

/// The seed of the task, the widths, the number of pairs at each width, and the training: the
/// learning rate of the mean-field parametrization is `RATE` times the width, that of the
/// parametrization of the neural tangent kernel is `RATE`.
const TASK_SEED: u64 = 7;
const WIDTHS: [usize; 3] = [16, 64, 256];
const PAIRS: u64 = 4;
const RATE: f64 = 0.2;
const BATCH: usize = 32;
const EPOCHS: usize = 40;

pub static EXPERIMENT: Experiment = Experiment {
    id: "linear-mode-connectivity-mean-field",
    title: "Loss barrier between two one-hidden-layer ReLU networks trained by SGD from different seeds in the mean-field parametrization, before and after their hidden units are matched, at widths 16 to 256",
    method: "The task, the networks, the training and the barrier are those of the experiment on linear mode \
             connectivity in the parametrization of the neural tangent kernel, with one change: the output is \
             divided by the width *m* instead of its square root. Inputs have 8 independent standard normal \
             coordinates, and the target is the sum of 4 ReLU units whose weight vectors are drawn uniformly on \
             the unit sphere (seed 7); 1000 training and 2000 test points are drawn. The network is \
             *f*(*x*) = *c* + Σⱼ *a*ⱼ relu(*w*ⱼ · *x* / √8 + *b*ⱼ) / *m*: every *w*ⱼ and *a*ⱼ starts standard \
             normal, and *b*ⱼ and *c* start at zero. It is trained by stochastic gradient descent on half the \
             squared error, with minibatches of 32 drawn without replacement, for 40 passes over the training \
             set, with learning rate 0.2 *m* on the *w*ⱼ, *b*ⱼ and *a*ⱼ and 0.2 on *c*, so that every unit \
             moves by an amount that does not shrink with the width. For *m* = 16, 64 and 256, four pairs of \
             networks are trained, each network from its own starting seed and with its own order of \
             minibatches (the seeds of the other experiment). The barrier between two networks is the largest \
             excess, over 21 evenly spaced points of the straight line between their parameters, of the test \
             loss over the straight line between the test losses of the two ends; it is measured as the \
             networks are, and again after the hidden units of the second are reordered to match those of the \
             first by the Hungarian algorithm, on the inner products of their incoming weights, biases and \
             outgoing weights. How far training moves the first layer is the Frobenius norm of the change of \
             the matrix of the *w*ⱼ over its norm at the start. It is measured for the eight networks at \
             *m* = 256, and for the first network of each pair trained at *m* = 256 in the parametrization of \
             the neural tangent kernel, with the output divided by √*m* and learning rate 0.2 on every \
             parameter. Each number is a mean over the pairs or the networks.",
    file: file!(),
    run,
};

/// How far training moved the first layer: the norm of the change of its weights over their
/// norm at the start.
fn moved(start: &Network, end: &Network) -> f64 {
    let change: f64 = end.w.iter().zip(&start.w).map(|(x, y)| (x - y).powi(2)).sum();
    let norm: f64 = start.w.iter().map(|x| x * x).sum();
    (change / norm).sqrt()
}

pub struct Measured {
    pub before: f64,
    pub after: f64,
    pub loss: f64,
    pub moved: f64,
}

pub fn measure(width: usize, train: &Data, test: &Data) -> Measured {
    let mut out = Measured {
        before: 0.0,
        after: 0.0,
        loss: 0.0,
        moved: 0.0,
    };
    let share = 1.0 / PAIRS as f64;
    for pair in 0..PAIRS {
        let (p0, q0) = (
            Network::new_mean_field(width, 100 + 2 * pair),
            Network::new_mean_field(width, 101 + 2 * pair),
        );
        let (mut p, mut q) = (p0.clone(), q0.clone());
        p.train(train, 200 + 2 * pair, RATE * width as f64, BATCH, EPOCHS);
        q.train(train, 201 + 2 * pair, RATE * width as f64, BATCH, EPOCHS);
        let aligned = q.permuted(&matching(&p, &q));
        out.before += share * barrier(&p, &q, test);
        out.after += share * barrier(&p, &aligned, test);
        out.loss += share * 0.5 * (p.loss(test) + q.loss(test));
        out.moved += share * 0.5 * (moved(&p0, &p) + moved(&q0, &q));
    }
    out
}

/// How far training moves the first layer at a width in the parametrization of the neural
/// tangent kernel, over the first network of each pair.
pub fn moved_lazily(width: usize, train: &Data) -> f64 {
    let share = 1.0 / PAIRS as f64;
    (0..PAIRS)
        .map(|pair| {
            let start = Network::new(width, 100 + 2 * pair);
            let mut end = start.clone();
            end.train(train, 200 + 2 * pair, RATE, BATCH, EPOCHS);
            share * moved(&start, &end)
        })
        .sum()
}

fn run() -> Vec<Finding> {
    let (train, test) = task(TASK_SEED);
    let m: Vec<Measured> = WIDTHS.iter().map(|&w| measure(w, &train, &test)).collect();
    let (narrow, middle, wide) = (&m[0], &m[1], &m[2]);
    vec![
        Finding {
            name: "width 256: how far the first layer moves, relative to its norm at the start".into(),
            value: wide.moved,
            expected: Expected::Near { value: 1.0, within: 0.1 },
        },
        Finding {
            name: "width 256, parametrization of the neural tangent kernel: how far the first layer moves".into(),
            value: moved_lazily(256, &train),
            expected: Expected::AtMost(0.15),
        },
        Finding {
            name: "width 256: barrier without matching".into(),
            value: wide.before,
            expected: Expected::Near { value: 0.25, within: 0.02 },
        },
        Finding {
            name: "width 16: barrier after matching".into(),
            value: narrow.after,
            expected: Expected::Near {
                value: 0.0045,
                within: 0.0005,
            },
        },
        Finding {
            name: "width 64: barrier after matching".into(),
            value: middle.after,
            expected: Expected::Near {
                value: 0.0026,
                within: 0.0003,
            },
        },
        Finding {
            name: "width 256: barrier after matching".into(),
            value: wide.after,
            expected: Expected::Near {
                value: 0.0008,
                within: 0.0001,
            },
        },
        Finding {
            name: "width 256: barrier after matching as a share of the barrier without".into(),
            value: wide.after / wide.before,
            expected: Expected::AtMost(0.01),
        },
        Finding {
            name: "width 256 against width 16: ratio of the barriers after matching".into(),
            value: wide.after / narrow.after,
            expected: Expected::AtMost(0.5),
        },
        Finding {
            name: "width 256: test loss of the trained networks".into(),
            value: wide.loss,
            expected: Expected::AtMost(0.005),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_batch_mean_field_step_follows_the_gradient_of_the_loss() {
        let (train, _) = task(TASK_SEED);
        let width = 8;
        let net = Network::new_mean_field(width, 11);
        let mut stepped = net.clone();
        let rate = 1e-4;
        stepped.train(&train, 0, rate, train.labels.len(), 1);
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
        // The output bias moves at the rate divided by the width.
        let (mut plus, mut minus) = (net.clone(), net.clone());
        plus.c += h;
        minus.c -= h;
        check((net.c - stepped.c) / (rate / width as f64), plus, minus);
    }
}
