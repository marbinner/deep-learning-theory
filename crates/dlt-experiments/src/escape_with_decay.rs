//! How much longer weight decay keeps small weights near the origin.

use dlt_figures::rng::Rng;

use crate::integrate::until;
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 2718;
/// The radius that counts as escaped.
const ESCAPED: f64 = 0.3;
const HIDDEN: usize = 3;
const INPUTS: usize = 2;
const EXAMPLES: usize = 5;

pub static EXPERIMENT: Experiment = Experiment {
    id: "escape-with-weight-decay",
    title: "Escape from a small start with weight decay, against the factor −log(1 − *ξ*)/*ξ*",
    method: "Gradient flow with weight decay from a random direction, with positive entries for the products, times a small number *ε*, solved by the method of Dormand and \
             Prince with a relative error of 10⁻⁹, up to the norm 0.3 of all weights. The losses are ½(1 − *w*₁…*w*ₙ)² \
             for *n* = 3 and 5 numbers, with *ε* = 0.001 and 0.003, and half the mean squared error of a tanh network with three \
             layers, two hidden layers of 3 units and no biases on 5 random examples with 2 inputs, with \
             *ε* = 0.001. First the time *T*₀ without weight decay is measured. Its law, part 1 of the theorem, is not tested. Then the weight decay is set to \
             *ξ*/((*n* − 2)*T*₀), where *n* is the order of the leading term, 3 for the network. Above the critical strength \
             the run ends at the time 20 *T*₀.",
    file: file!(),
    run,
};

/// The descent direction of ½(1 − w₁…wₙ)².
fn product(w: &[f64], out: &mut [f64]) {
    let whole: f64 = w.iter().product();
    for (i, slot) in out.iter_mut().enumerate() {
        let others: f64 = w.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, x)| x).product();
        *slot = (1.0 - whole) * others;
    }
}

/// The descent direction of a tanh network with two hidden layers and no biases.
fn network(examples: &[([f64; INPUTS], f64)], w: &[f64], out: &mut [f64]) {
    let (first, rest) = w.split_at(HIDDEN * INPUTS);
    let (second, last) = rest.split_at(HIDDEN * HIDDEN);
    out.fill(0.0);
    for (x, y) in examples {
        let one: [f64; HIDDEN] = std::array::from_fn(|i| (0..INPUTS).map(|j| first[i * INPUTS + j] * x[j]).sum::<f64>().tanh());
        let two: [f64; HIDDEN] = std::array::from_fn(|i| (0..HIDDEN).map(|j| second[i * HIDDEN + j] * one[j]).sum::<f64>().tanh());
        let output: f64 = last.iter().zip(two).map(|(a, h)| a * h).sum();
        let error = (y - output) / examples.len() as f64;
        let back: [f64; HIDDEN] = std::array::from_fn(|i| error * last[i] * (1.0 - two[i] * two[i]));
        for i in 0..HIDDEN {
            out[HIDDEN * (INPUTS + HIDDEN) + i] += error * two[i];
            let below = (0..HIDDEN).map(|k| back[k] * second[k * HIDDEN + i]).sum::<f64>() * (1.0 - one[i] * one[i]);
            for j in 0..HIDDEN {
                out[HIDDEN * INPUTS + i * HIDDEN + j] += back[i] * one[j];
            }
            for j in 0..INPUTS {
                out[i * INPUTS + j] += below * x[j];
            }
        }
    }
}

fn norm(w: &[f64]) -> f64 {
    w.iter().map(|x| x * x).sum::<f64>().sqrt()
}

fn run() -> Vec<Finding> {
    let mut rng = Rng::new(SEED);
    let examples: Vec<([f64; INPUTS], f64)> = (0..EXAMPLES)
        .map(|_| (std::array::from_fn(|_| rng.normal()), rng.normal()))
        .collect();
    let mut direction = |size: usize, positive: bool| {
        let mut u: Vec<f64> = (0..size)
            .map(|_| if positive { rng.normal().abs() } else { rng.normal() })
            .collect();
        let length = norm(&u);
        u.iter_mut().for_each(|x| *x /= length);
        u
    };
    type Descent<'a> = Box<dyn Fn(&[f64], &mut [f64]) + 'a>;
    let losses: [(&str, Descent, i32, f64, Vec<f64>); 3] = [
        ("product of 3 weights", Box::new(product), 3, 1e-3, direction(3, true)),
        ("product of 5 weights", Box::new(product), 5, 3e-3, direction(5, true)),
        (
            "tanh network",
            Box::new(|w: &[f64], out: &mut [f64]| network(&examples, w, out)),
            3,
            1e-3,
            direction(HIDDEN * (INPUTS + HIDDEN + 1), false),
        ),
    ];
    let mut found = Vec::new();
    for (name, descent, order, scale, u) in &losses {
        let start: Vec<f64> = u.iter().map(|x| scale * x).collect();
        let escape = |decay: f64, end: f64| {
            let field = |w: &[f64], out: &mut [f64]| {
                descent(w, out);
                out.iter_mut().zip(w).for_each(|(slot, x)| *slot -= decay * x);
            };
            until(field, start.clone(), end, 1e-9, |w| norm(w) >= ESCAPED).map(|(time, _)| time)
        };
        let free = escape(0.0, f64::INFINITY).expect("the weights escape");
        let critical = 1.0 / (f64::from(order - 2) * free);
        for share in [0.3, 0.6, 0.9] {
            let expected = -f64::ln_1p(-share) / share;
            let time = escape(share * critical, 100.0 * free).unwrap_or(f64::INFINITY);
            found.push(Finding {
                name: format!("{name}: escape time over *T*₀ at *ξ* = {share}"),
                value: time / free,
                expected: Expected::Near {
                    value: expected,
                    within: 0.02 * expected,
                },
            });
        }
        let trapped = escape(1.1 * critical, 20.0 * free);
        found.push(Finding {
            name: format!("{name}: number of escapes up to the time 20 *T*₀ at *ξ* = 1.1"),
            value: f64::from(u8::from(trapped.is_some())),
            expected: Expected::AtMost(0.0),
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_network_descends_its_loss() {
        let mut rng = Rng::new(1);
        let examples: Vec<([f64; INPUTS], f64)> = (0..EXAMPLES)
            .map(|_| (std::array::from_fn(|_| rng.normal()), rng.normal()))
            .collect();
        let loss = |w: &[f64]| {
            let (first, rest) = w.split_at(HIDDEN * INPUTS);
            let (second, last) = rest.split_at(HIDDEN * HIDDEN);
            let layer = |m: &[f64], x: &[f64]| -> Vec<f64> {
                m.chunks(x.len())
                    .map(|row| row.iter().zip(x).map(|(a, b)| a * b).sum::<f64>().tanh())
                    .collect()
            };
            let square = |(x, y): &([f64; INPUTS], f64)| {
                let h = layer(second, &layer(first, x));
                (last.iter().zip(h).map(|(a, h)| a * h).sum::<f64>() - y).powi(2)
            };
            examples.iter().map(square).sum::<f64>() / (2 * EXAMPLES) as f64
        };
        let w: Vec<f64> = (0..HIDDEN * (INPUTS + HIDDEN + 1)).map(|_| rng.normal()).collect();
        let mut down = vec![0.0; w.len()];
        network(&examples, &w, &mut down);
        for i in 0..w.len() {
            let at = |h: f64| {
                let mut moved = w.clone();
                moved[i] += h;
                loss(&moved)
            };
            let slope = (at(1e-5) - at(-1e-5)) / 2e-5;
            assert!((slope + down[i]).abs() < 1e-8, "{i}: {slope} against {}", -down[i]);
        }
    }
}
