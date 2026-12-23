//! Recovers the Taylor series of a loss landscape at a minimum from the expansion of one loss curve, in
//! exact arithmetic.

use dlt_figures::rng::Rng;

use crate::linear_state_rank::{inverse, minus, plus, random, times};
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 4177;

pub static EXPERIMENT: Experiment = Experiment {
    id: "a-loss-landscape-from-one-loss-curve",
    title: "A loss landscape recovered from the expansion of one loss curve",
    method: "A loss of *p* weights is given by its Taylor series at a minimum, with curvatures and all coefficients from \
             the third order on drawn at random from the integers modulo the prime 2⁶¹ − 1. A run that approaches the \
             minimum is a power series in the *p* functions *aᵢ*exp(−*κᵢt*) for gradient flow, and in *aᵢ*(1 − *ηκᵢ*)ᵏ \
             for gradient descent with the learning rate one. Its coefficients and those of the loss curve are computed \
             exactly. From the coefficients of the loss curve and the curvatures alone the Taylor coefficients of the \
             loss are then computed, one order after the other: with those of lower order and zeros in place of the \
             others the coefficients of the curve are computed again, and the difference is divided by the factor of the \
             theorem. In the last part a loss of two weights with real numbers is trained by the Runge-Kutta method with \
             a time step of 0.001, and the curve is compared with its expansion up to the order 12.",
    file: file!(),
    run,
};

/// The numbers that the calculation is done with.
trait Field: Copy {
    const ZERO: Self;
    const ONE: Self;
    fn add(self, other: Self) -> Self;
    fn subtract(self, other: Self) -> Self;
    fn multiply(self, other: Self) -> Self;
    fn divide(self, other: Self) -> Self;
    fn whole(count: usize) -> Self;
}

impl Field for u64 {
    const ZERO: u64 = 0;
    const ONE: u64 = 1;
    fn add(self, other: u64) -> u64 {
        plus(self, other)
    }
    fn subtract(self, other: u64) -> u64 {
        minus(self, other)
    }
    fn multiply(self, other: u64) -> u64 {
        times(self, other)
    }
    fn divide(self, other: u64) -> u64 {
        times(self, inverse(other))
    }
    fn whole(count: usize) -> u64 {
        count as u64
    }
}

impl Field for f64 {
    const ZERO: f64 = 0.0;
    const ONE: f64 = 1.0;
    fn add(self, other: f64) -> f64 {
        self + other
    }
    fn subtract(self, other: f64) -> f64 {
        self - other
    }
    fn multiply(self, other: f64) -> f64 {
        self * other
    }
    fn divide(self, other: f64) -> f64 {
        self / other
    }
    fn whole(count: usize) -> f64 {
        count as f64
    }
}

/// Power series in *p* variables up to an order, as lists of coefficients.
struct Ring {
    weights: usize,
    order: usize,
    /// The exponents, sorted by their order.
    exponents: Vec<Vec<usize>>,
    /// The products of two exponents that are kept: the two factors and the result.
    products: Vec<(usize, usize, usize)>,
}

impl Ring {
    fn new(weights: usize, order: usize) -> Self {
        let mut exponents: Vec<Vec<usize>> = vec![vec![]];
        for _ in 0..weights {
            let longer = exponents.iter().flat_map(|e| {
                let left = order - e.iter().sum::<usize>();
                (0..=left).map(move |k| e.iter().copied().chain([k]).collect())
            });
            exponents = longer.collect();
        }
        exponents.sort_by_key(|e| (e.iter().sum::<usize>(), e.clone()));
        let find = |e: &Vec<usize>| exponents.iter().position(|x| x == e);
        let mut products = Vec::new();
        for (i, x) in exponents.iter().enumerate() {
            for (j, y) in exponents.iter().enumerate() {
                let sum = x.iter().zip(y).map(|(a, b)| a + b).collect();
                products.extend(find(&sum).map(|k| (i, j, k)));
            }
        }
        Ring {
            weights,
            order,
            exponents,
            products,
        }
    }

    fn size(&self, at: usize) -> usize {
        self.exponents[at].iter().sum()
    }

    /// The place of an exponent with one factor less of one variable.
    fn lowered(&self, at: usize, i: usize) -> usize {
        let mut exponent = self.exponents[at].clone();
        exponent[i] -= 1;
        self.exponents.iter().position(|x| *x == exponent).expect("a lower order")
    }

    fn product<T: Field>(&self, x: &[T], y: &[T]) -> Vec<T> {
        let mut result = vec![T::ZERO; x.len()];
        for &(i, j, k) in &self.products {
            result[k] = result[k].add(x[i].multiply(y[j]));
        }
        result
    }

    /// All products of powers of the given series, one for each exponent.
    fn powers<T: Field>(&self, point: &[Vec<T>]) -> Vec<Vec<T>> {
        let mut one = vec![T::ZERO; self.exponents.len()];
        one[0] = T::ONE;
        let mut powers = vec![one];
        for at in 1..self.exponents.len() {
            let i = self.exponents[at].iter().position(|&k| k > 0).expect("a variable");
            powers.push(self.product(&powers[self.lowered(at, i)], &point[i]));
        }
        powers
    }

    fn weighted(&self, at: usize, curvatures: &[f64]) -> f64 {
        self.exponents[at].iter().zip(curvatures).map(|(&k, c)| k as f64 * c).sum()
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Rule {
    Flow,
    Descent,
}

/// How a mode with a given exponent moves: its rate for gradient flow, its factor for a step of
/// gradient descent.
fn motion<T: Field>(rule: Rule, exponent: &[usize], curvatures: &[T]) -> T {
    let pairs = exponent.iter().zip(curvatures);
    match rule {
        Rule::Flow => pairs.fold(T::ZERO, |sum, (&k, &c)| sum.add(T::whole(k).multiply(c))),
        Rule::Descent => pairs.fold(T::ONE, |product, (&k, &c)| {
            (0..k).fold(product, |x, _| x.multiply(T::ONE.subtract(c)))
        }),
    }
}

/// The path of the weights and the loss along it, as power series in the modes. The Taylor coefficients of
/// the loss from the third order on are given by exponent.
fn expansion<T: Field>(ring: &Ring, rule: Rule, curvatures: &[T], taylor: &[T]) -> (Vec<Vec<T>>, Vec<T>) {
    let p = ring.weights;
    let unit = |i: usize| (0..p).map(|j| usize::from(i == j)).collect::<Vec<_>>();
    let mut point = vec![vec![T::ZERO; ring.exponents.len()]; p];
    for (i, series) in point.iter_mut().enumerate() {
        let at = ring.exponents.iter().position(|e| *e == unit(i)).expect("the first order");
        series[at] = T::ONE;
    }
    for order in 2..ring.order {
        let powers = ring.powers(&point);
        for i in 0..p {
            let mut pull = vec![T::ZERO; ring.exponents.len()];
            for (at, &coefficient) in taylor.iter().enumerate() {
                let k = ring.exponents[at][i];
                if ring.size(at) >= 3 && k > 0 {
                    let factor = T::whole(k).multiply(coefficient);
                    for (sum, &x) in pull.iter_mut().zip(&powers[ring.lowered(at, i)]) {
                        *sum = sum.add(factor.multiply(x));
                    }
                }
            }
            let own = motion(rule, &unit(i), curvatures);
            for at in (0..ring.exponents.len()).filter(|&at| ring.size(at) == order) {
                let moved = motion(rule, &ring.exponents[at], curvatures);
                let over = if rule == Rule::Flow {
                    moved.subtract(own)
                } else {
                    own.subtract(moved)
                };
                point[i][at] = pull[at].divide(over);
            }
        }
    }
    let powers = ring.powers(&point);
    let mut loss = vec![T::ZERO; ring.exponents.len()];
    for (at, power) in powers.iter().enumerate() {
        let coefficient = match ring.size(at) {
            0 | 1 => T::ZERO,
            2 => match ring.exponents[at].iter().position(|&k| k == 2) {
                Some(i) => curvatures[i].divide(T::whole(2)),
                None => T::ZERO,
            },
            _ => taylor[at],
        };
        for (sum, &x) in loss.iter_mut().zip(power) {
            *sum = sum.add(coefficient.multiply(x));
        }
    }
    (point, loss)
}

/// The factor of the theorem.
fn factor<T: Field>(ring: &Ring, rule: Rule, curvatures: &[T], at: usize) -> T {
    let exponent = &ring.exponents[at];
    let all = motion(rule, exponent, curvatures);
    exponent.iter().zip(curvatures).fold(T::ONE, |sum, (&k, &c)| {
        let k = T::whole(k);
        sum.add(match rule {
            Rule::Flow => k.multiply(c).divide(all.subtract(c.add(c))),
            Rule::Descent => {
                let q = T::ONE.subtract(c);
                k.multiply(q).multiply(c).divide(q.multiply(q).subtract(all))
            }
        })
    })
}

/// How many Taylor coefficients there are and how many are recovered from the loss curve.
fn recovered(weights: usize, order: usize, rule: Rule, rng: &mut Rng) -> (usize, usize) {
    let ring = Ring::new(weights, order);
    let curvatures: Vec<u64> = (0..weights).map(|_| random(rng)).collect();
    let kept = |at: usize| ring.size(at) >= 3;
    let truth: Vec<u64> = (0..ring.exponents.len()).map(|at| if kept(at) { random(rng) } else { 0 }).collect();
    let (_, curve) = expansion(&ring, rule, &curvatures, &truth);
    let mut found = vec![0; truth.len()];
    for current in 3..=order {
        let (_, without) = expansion(&ring, rule, &curvatures, &found);
        for at in (0..truth.len()).filter(|&at| ring.size(at) == current) {
            found[at] = times(minus(curve[at], without[at]), inverse(factor(&ring, rule, &curvatures, at)));
        }
    }
    let all = (0..truth.len()).filter(|&at| kept(at));
    (all.clone().count(), all.filter(|&at| found[at] == truth[at]).count())
}

/// The largest difference between a loss curve and its expansion, relative to the loss.
fn mismatch() -> f64 {
    let ring = Ring::new(2, 12);
    let curvatures = [1.0, 2f64.sqrt()];
    let cubic = |e: &Vec<usize>| match e[..] {
        [3, 0] => 0.3,
        [2, 1] => -0.5,
        [1, 2] => 0.4,
        [0, 3] => 0.2,
        [2, 2] => 0.6,
        [4, 0] => 0.25,
        _ => 0.0,
    };
    let taylor: Vec<f64> = ring.exponents.iter().map(cubic).collect();
    let (point, loss) = expansion(&ring, Rule::Flow, &curvatures, &taylor);
    let start = [0.06f64, -0.05];
    let modes = |t: f64| -> Vec<f64> {
        let power = |e: &Vec<usize>| start[0].powi(e[0] as i32) * start[1].powi(e[1] as i32);
        let all = ring.exponents.iter().enumerate();
        all.map(|(at, e)| power(e) * (-ring.weighted(at, &curvatures) * t).exp()).collect()
    };
    let value = |series: &[f64], t: f64| series.iter().zip(modes(t)).map(|(x, y)| x * y).sum::<f64>();
    let height = |x: [f64; 2]| {
        let quadratic = (x[0] * x[0] * curvatures[0] + x[1] * x[1] * curvatures[1]) / 2.0;
        let terms = ring.exponents.iter().zip(&taylor);
        quadratic + terms.map(|(e, c)| c * x[0].powi(e[0] as i32) * x[1].powi(e[1] as i32)).sum::<f64>()
    };
    let slope = |x: [f64; 2]| {
        let [a, b] = x;
        [
            -(curvatures[0] * a + 0.9 * a * a - a * b + 0.4 * b * b + 1.2 * a * b * b + a.powi(3)),
            -(curvatures[1] * b - 0.5 * a * a + 0.8 * a * b + 0.6 * b * b + 1.2 * a * a * b),
        ]
    };
    let mut x = [value(&point[0], 0.0), value(&point[1], 0.0)];
    let step = 1e-3;
    let mut worst = 0f64;
    for k in 0..=3000 {
        let t = k as f64 * step;
        worst = worst.max((height(x) / value(&loss, t) - 1.0).abs());
        let shifted = |v: [f64; 2], by: f64| [x[0] + by * v[0], x[1] + by * v[1]];
        let first = slope(x);
        let second = slope(shifted(first, step / 2.0));
        let third = slope(shifted(second, step / 2.0));
        let fourth = slope(shifted(third, step));
        for i in 0..2 {
            x[i] += step / 6.0 * (first[i] + 2.0 * second[i] + 2.0 * third[i] + fourth[i]);
        }
    }
    worst
}

fn run() -> Vec<Finding> {
    let mut found = Vec::new();
    let mut add = |name: String, value: f64, expected: Expected| found.push(Finding { name, value, expected });
    let mut rng = Rng::new(SEED);
    for (rule, text) in [(Rule::Flow, "gradient flow"), (Rule::Descent, "gradient descent")] {
        for (weights, order) in [(1, 9), (2, 7), (3, 6), (4, 5)] {
            let (all, right) = recovered(weights, order, rule, &mut rng);
            let name = format!("{text}, {weights} weights: Taylor coefficients of the orders 3 to {order} recovered, of {all}");
            let expected = Expected::Near {
                value: all as f64,
                within: 0.0,
            };
            add(name, right as f64, expected);
        }
    }
    add(
        "two weights: largest relative difference between the loss curve and its expansion".into(),
        mismatch(),
        Expected::Near { value: 0.0, within: 1e-6 },
    );
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_factor_is_never_zero() {
        // With real curvatures the factor is above one, or below zero if one mode has more than half of the rate.
        let ring = Ring::new(2, 6);
        for curvatures in [[1.0, 1.7], [1.0, 3.3], [0.2, 5.1]] {
            for at in (0..ring.exponents.len()).filter(|&at| ring.size(at) >= 3) {
                let exponent = &ring.exponents[at];
                let half = ring.weighted(at, &curvatures) / 2.0;
                let one_leads = exponent.iter().zip(curvatures).any(|(&k, c)| k > 0 && c > half);
                let value = factor(&ring, Rule::Flow, &curvatures, at);
                assert!(if one_leads { value < 0.0 } else { value > 1.0 });
            }
        }
    }
}
