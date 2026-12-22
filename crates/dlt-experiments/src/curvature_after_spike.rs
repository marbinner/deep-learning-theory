//! The curvature that SGD with one example per step leaves after its loss spike, in a two-layer
//! linear network on scalar inputs with zero labels: against the explicit law for inputs of nearly
//! equal size, and against starts of different sizes for inputs that differ more.

use dlt_figures::rng::Rng;

use crate::{Expected, Experiment, Finding};

const SEED: u64 = 1905;
/// How many runs of SGD are made from every start.
const RUNS: usize = 8000;
/// The relative spread of the two squared inputs in the first part: they are 1 - SPREAD and
/// 1 + SPREAD, equally likely.
const SPREAD: f64 = 0.05;
/// The size of the output at the start of the first part, in units of the noise scale.
const START: f64 = 1e-3;
/// Below this output a run whose curvature is below the critical value is decided by the
/// probability that it returns to an output `BACK` times as large.
const SMALL: f64 = 1e-14;
/// How much larger the output is where a run goes on after it has returned.
const BACK: f64 = (1u64 << 20) as f64;

pub static EXPERIMENT: Experiment = Experiment {
    id: "curvature-after-spike",
    title: "Curvature that SGD leaves after its loss spike in a two-layer linear network",
    method: "Runs SGD with one example per step on a two-layer linear network with scalar inputs and \
             labels zero, by its exact recursion for two numbers: *m*, the learning rate times the \
             output at the input 1 over the square root of the width, and *ℓ*, the learning rate times the \
             curvature. A step on an input with square *x* sends *m* to (1 − *ℓx* + *x*²*m*²)*m* and \
             *ℓ* to *ℓ* − *m*²*x*(4 − *ℓx*). Every law is estimated from 8000 runs. When *m* is below 10⁻¹⁴ in \
             size and *ℓ* is below the critical value, *ℓ* no longer changes until *m* has grown again. \
             The run then goes on from 2²⁰*m* with the probability 2^(−20*θ*), and ends otherwise. Here \
             *θ* is the positive number for which |1 − *ℓx*|^*θ* has the mean one, so this is the probability \
             that *m* grows back so far, up to the size of one step. \
             First part: the squares are 0.95 and 1.05, equally likely, so the noise scale *h* = 4 Var *x* \
             is 0.01 and the critical value of *ℓ* is 2/(1 − 0.0025). The runs start *y* noise scales \
             above the critical value with *m* = 0.001 *h*, and *T* is the distance below the critical value, \
             in noise scales, at which *ℓ* ends. For *y* = 0 the measured law is compared with the \
             exponential law of mean one by the largest distance between the two distribution functions \
             (the Kolmogorov–Smirnov distance). For *y* = 1 the means of *T*, of exp(−*T*) and of (*T* − 1)² are compared with \
             the values of the theorem, for which its renewal equation is solved on a grid of 2000 cells. \
             The same start is then used for squares with a skewed law, 1 − 3*e* with probability 0.1 and \
             1 + *e*/3 with probability 0.9, for *e* = 0.05 and *e* = 0.025, with *h* = 4*e*². \
             Second part: the largest distance between the measured distribution functions of the \
             final *ℓ* for two starting values of *m*, which stand for two widths. The first pair is \
             10⁻⁹ and 10⁻⁹/√2, the second is 10⁻⁹ and 10⁻⁹/2. The inputs have the squares 1 and 1.69, equally likely, \
             from *ℓ* = 2.1, also with the pair 0.02 and 0.02/√2, and then the squares 1 with probability 0.3 and 2 with probability 0.7, \
             from *ℓ* = 1.5, where every step with small *m* multiplies *m* by −2 or by −1/2.",
    file: file!(),
    run,
};

/// Two inputs, by their squares, and the probability of the first.
#[derive(Clone, Copy)]
struct Inputs {
    squares: [f64; 2],
    first: f64,
}

impl Inputs {
    /// The mean logarithm of the factor by which a step multiplies a small output.
    fn drift(&self, curvature: f64) -> f64 {
        let log = |x: f64| (1.0 - curvature * x).abs().ln();
        self.first * log(self.squares[0]) + (1.0 - self.first) * log(self.squares[1])
    }

    /// The zero of the drift below a start at which the drift is positive.
    fn critical(&self, start: f64) -> f64 {
        // At the reciprocal of the smaller square the drift is minus infinity.
        let (mut low, mut high) = (1.0 / self.squares[0].min(self.squares[1]), start);
        for _ in 0..100 {
            let middle = 0.5 * (low + high);
            if self.drift(middle) > 0.0 { high = middle } else { low = middle }
        }
        0.5 * (low + high)
    }

    /// The mean of the power `theta` of the factor by which a step multiplies a small output.
    fn growth(&self, curvature: f64, theta: f64) -> f64 {
        let power = |x: f64| (1.0 - curvature * x).abs().powf(theta);
        self.first * power(self.squares[0]) + (1.0 - self.first) * power(self.squares[1])
    }

    /// The probability that a small output at a curvature below the critical one grows to `BACK`
    /// times its size, up to the size of one step.
    fn comes_back(&self, curvature: f64) -> f64 {
        if self.squares.iter().all(|x| (1.0 - curvature * x).abs() <= 1.0) {
            return 0.0;
        }
        if self.drift(curvature) >= 0.0 {
            return 1.0;
        }
        let mut high = 1.0;
        while self.growth(curvature, high) < 1.0 {
            high *= 2.0;
        }
        let mut low = high;
        while self.growth(curvature, low) >= 1.0 && low > 1e-12 {
            high = low;
            low *= 0.5;
        }
        for _ in 0..50 {
            let middle = 0.5 * (low + high);
            if self.growth(curvature, middle) < 1.0 {
                low = middle
            } else {
                high = middle
            }
        }
        BACK.powf(-low)
    }

    /// Where the curvature ends.
    fn end(&self, start: f64, output: f64, critical: f64, rng: &mut Rng) -> f64 {
        let (mut l, mut m) = (start, output);
        loop {
            let x = self.squares[usize::from(rng.uniform() >= self.first)];
            let next = (1.0 - l * x + x * x * m * m) * m;
            l -= m * m * x * (4.0 - l * x);
            m = next;
            if l < critical && m.abs() < SMALL {
                if m == 0.0 || rng.uniform() >= self.comes_back(l) {
                    return l;
                }
                m *= BACK;
            }
        }
    }

    /// The final curvatures of many runs, sorted.
    fn law(&self, start: f64, output: f64, seed: u64) -> Vec<f64> {
        let critical = self.critical(start);
        let mut rng = Rng::new(seed);
        let mut ends: Vec<f64> = (0..RUNS).map(|_| self.end(start, output, critical, &mut rng)).collect();
        ends.sort_by(f64::total_cmp);
        ends
    }
}

/// The largest distance between the distribution functions of two samples of the same size.
fn distance(a: &[f64], b: &[f64]) -> f64 {
    let (mut i, mut j, mut most) = (0, 0, 0usize);
    while i < a.len() && j < b.len() {
        let at = a[i].min(b[j]);
        while i < a.len() && a[i] <= at {
            i += 1;
        }
        while j < b.len() && b[j] <= at {
            j += 1;
        }
        most = most.max(i.abs_diff(j));
    }
    most as f64 / a.len() as f64
}

/// The exponential integral, the integral of exp(-r)/r from `x` to infinity.
fn exponential_integral(x: f64) -> f64 {
    if x < 1.0 {
        const EULER: f64 = 0.577_215_664_901_532_9;
        let (mut sum, mut term) = (-EULER - x.ln(), 1.0);
        for k in 1..40 {
            term *= -x / k as f64;
            sum -= term / k as f64;
        }
        return sum;
    }
    // The continued fraction, from its end.
    let mut tail = 0.0;
    for k in (1..200).rev() {
        tail = k as f64 / (1.0 + k as f64 / (x + tail));
    }
    (-x).exp() / (x + tail)
}

/// The solution at `y` of W(y) = 1 + the integral over r from 0 to y of W(y - r)(q + E1(r)).
fn renewal(q: f64, y: f64) -> f64 {
    const CELLS: usize = 2000;
    let width = y / CELLS as f64;
    let kernel = |r: f64| {
        if r == 0.0 {
            0.0
        } else {
            r * exponential_integral(r) + 1.0 - (-r).exp() + q * r
        }
    };
    let mass: Vec<f64> = (0..CELLS)
        .map(|k| kernel((k + 1) as f64 * width) - kernel(k as f64 * width))
        .collect();
    let mut w = vec![1.0; CELLS + 1];
    for k in 1..=CELLS {
        let known: f64 = (1..k).map(|j| 0.5 * mass[j] * (w[k - j] + w[k - j - 1])).sum();
        w[k] = (1.0 + known + 0.5 * mass[0] * w[k - 1]) / (1.0 - 0.5 * mass[0]);
    }
    w[CELLS]
}

/// The mean of exp(-theta T) for a start `y` noise scales above the critical curvature.
fn transform(theta: f64, y: f64) -> f64 {
    (theta * y).exp() - theta / (1.0 + theta) * renewal(theta - theta.ln_1p(), y)
}

/// The mean of T.
fn mean(y: f64) -> f64 {
    renewal(0.0, y) - y
}

fn run() -> Vec<Finding> {
    let near = Inputs {
        squares: [1.0 - SPREAD, 1.0 + SPREAD],
        first: 0.5,
    };
    // Squares with the mean one and the variance `spread` squared, and a skewed law.
    let skewed = |spread: f64| Inputs {
        squares: [1.0 - 3.0 * spread, 1.0 + spread / 3.0],
        first: 0.1,
    };
    let drops = |inputs: Inputs, spread: f64, y: f64, seed: u64| -> Vec<f64> {
        let scale = 4.0 * spread * spread;
        let critical = inputs.critical(2.0 + 3.0 * scale);
        let mut rng = Rng::new(seed);
        let mut drops: Vec<f64> = (0..RUNS)
            .map(|_| (critical - inputs.end(critical + y * scale, START * scale, critical, &mut rng)) / scale)
            .collect();
        drops.sort_by(f64::total_cmp);
        drops
    };
    let runs = RUNS as f64;
    let at_critical = drops(near, SPREAD, 0.0, SEED);
    let to_exponential = at_critical
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let law = 1.0 - (-t).exp();
            (law - i as f64 / runs).abs().max((law - (i + 1) as f64 / runs).abs())
        })
        .fold(0.0, f64::max);
    let above = drops(near, SPREAD, 1.0, SEED + 1);
    let mut findings = vec![
        Finding {
            name: "start at the critical curvature: distance of the law of *T* from the exponential law".to_string(),
            value: to_exponential,
            expected: Expected::AtMost(0.02),
        },
        Finding {
            name: "start one noise scale above: mean of *T*".to_string(),
            value: above.iter().sum::<f64>() / runs,
            expected: Expected::Near {
                value: mean(1.0),
                within: 0.08,
            },
        },
        Finding {
            name: "start one noise scale above: mean of exp(−*T*)".to_string(),
            value: above.iter().map(|t| (-t).exp()).sum::<f64>() / runs,
            expected: Expected::Near {
                value: transform(1.0, 1.0),
                within: 0.008,
            },
        },
        Finding {
            name: "start one noise scale above: mean of (*T* − 1)²".to_string(),
            value: above.iter().map(|t| (t - 1.0).powi(2)).sum::<f64>() / runs,
            expected: Expected::Near { value: 4.0, within: 0.4 },
        },
    ];
    for (i, (spread, bound)) in [(0.05, Expected::AtLeast(0.2)), (0.025, Expected::AtMost(0.2))]
        .into_iter()
        .enumerate()
    {
        let ends = drops(skewed(spread), spread, 1.0, SEED + 5 + i as u64);
        findings.push(Finding {
            name: format!("skewed squares, *e* = {spread}, start one noise scale above: mean of *T* less its limit"),
            value: ends.iter().sum::<f64>() / runs - mean(1.0),
            expected: bound,
        });
    }
    let general = Inputs {
        squares: [1.0, 1.69],
        first: 0.5,
    };
    let lattice = Inputs {
        squares: [1.0, 2.0],
        first: 0.3,
    };
    let root = std::f64::consts::SQRT_2;
    for (name, inputs, start, bounds) in [
        ("squares 1 and 1.69", general, 2.1, [Expected::AtMost(0.04), Expected::AtMost(0.04)]),
        ("squares 1 and 2", lattice, 1.5, [Expected::AtLeast(0.15), Expected::AtMost(0.04)]),
    ] {
        let base = inputs.law(start, 1e-9, SEED + 2);
        for (i, (factor, text)) in [(root, "√2"), (2.0, "2")].into_iter().enumerate() {
            let other = inputs.law(start, 1e-9 / factor, SEED + 3 + i as u64);
            findings.push(Finding {
                name: format!("{name}: distance of the final laws when *m* starts {text} times smaller"),
                value: distance(&base, &other),
                expected: bounds[i],
            });
        }
    }
    findings.push(Finding {
        name: "squares 1 and 1.69: distance of the final laws from *m* = 0.02 and from 0.02/√2".to_string(),
        value: distance(&general.law(2.1, 0.02, SEED + 7), &general.law(2.1, 0.02 / root, SEED + 8)),
        expected: Expected::AtLeast(0.1),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closed_form_has_its_known_values() {
        // Values of the exponential integral from tables.
        assert!((exponential_integral(0.5) - 0.559_773_594_8).abs() < 1e-9);
        assert!((exponential_integral(2.0) - 0.048_900_510_7).abs() < 1e-9);
        // At the critical curvature the law is exponential with mean one.
        assert!((transform(1.0, 1e-9) - 0.5).abs() < 1e-6);
        assert!((mean(1e-9) - 1.0).abs() < 1e-6);
        // Far above it the mean is the start plus 4/3.
        assert!((mean(6.0) - 6.0 - 4.0 / 3.0).abs() < 1e-3);
        // The second moment around one is (1 + y)^2: from the transform, by differences, with the
        // error of the first order removed.
        let second = |t: f64| (1.0 - 2.0 * transform(t, 1.0) + transform(2.0 * t, 1.0)) / (t * t);
        let second = 2.0 * second(0.01) - second(0.02);
        assert!((second - (4.0 - 1.0 + 2.0 * mean(1.0))).abs() < 0.05, "{second}");
    }
}
