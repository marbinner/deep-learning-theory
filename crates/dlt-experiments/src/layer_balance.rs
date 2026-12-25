//! The time a ReLU neuron needs to find a hidden direction, by which of its layers starts larger.

use std::f64::consts::PI;

use crate::integrate::stiff_until;
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "layer-balance-search-time",
    title: "Time for a ReLU neuron to find a hidden direction, against the four laws of the theorem",
    method: "Gradient flow of the expected squared loss of a ReLU neuron, for a label that is the normalized Hermite \
             polynomial of degree *κ* = 4 or 6 of the hidden coordinate of a Gaussian input. The equations of the proof \
             for the ratio *β* of the output weight to the length of the weight vector and for the overlap *s* are \
             solved in the logarithms of *β* and *s* by a Rosenbrock method with two stages, up to the overlap ½. \
             Without weight decay the squared layer norms are 1.6 and 0.4, 1 and 1, or 0.4 and 1.6, and with weight \
             decay 0.2 they are 1.6 and 0.4 or the reverse. The measured time is divided by the leading term of the theorem. For the \
             logarithmic law, the leading term is subtracted, and the rest is compared at two starts.",
    file: file!(),
    run,
};

/// The size of the coefficient of degree *κ* of the ReLU in the normalized Hermite polynomials.
fn coefficient(degree: i32) -> f64 {
    let odd: f64 = (1..=degree - 3).step_by(2).map(f64::from).product();
    let factorial: f64 = (1..=degree).map(f64::from).product();
    odd / (2.0 * PI * factorial).sqrt()
}

/// The time at which the overlap reaches one half. `first` and `last` are the squared norms of
/// the weight vector and of the output weight at the start.
fn time(degree: i32, first: f64, last: f64, decay: f64, start: f64) -> f64 {
    let (c, k) = (coefficient(degree), f64::from(degree));
    let field = |t: f64, [log_b, log_s]: [f64; 2]| {
        let (b, s) = (log_b.exp(), log_s.exp());
        let charge = (first - last) * (-2.0 * decay * t).exp();
        let push = c * s.powi(degree);
        let turn = k * c * b * s.powi(degree - 2);
        (
            [-0.5 * charge + push * (1.0 / b - b), turn * (1.0 - s * s)],
            [
                [-push * (1.0 / b + b), k * push * (1.0 / b - b)],
                [turn * (1.0 - s * s), turn * ((k - 2.0) * (1.0 - s * s) - 2.0 * s * s)],
            ],
        )
    };
    stiff_until(field, [0.5 * (last / first).ln(), start.ln()], 1e-6, |[_, log_s]| {
        log_s >= 0.5f64.ln()
    })
}

fn run() -> Vec<Finding> {
    let mut found = Vec::new();
    let mut add = |name: String, value: f64, target: f64, within: f64| {
        found.push(Finding {
            name,
            value,
            expected: Expected::Near { value: target, within },
        });
    };
    for degree in [4, 6] {
        let (c, k) = (coefficient(degree), f64::from(degree));
        let start = 0.01f64;
        let equal = start.powi(2 - degree) / (k * (k - 2.0) * c);
        add(
            format!("*κ* = {degree}, equal layers, start at 0.01: time over the leading term"),
            time(degree, 1.0, 1.0, 0.0, start) / equal,
            1.0,
            0.01,
        );
        // The difference of the squared layer norms 1.6 and 0.4.
        let charge = 1.2;
        let silent = charge * start.powi(2 - 2 * degree) / (4.0 * k * (k - 1.0) * c * c);
        add(
            format!("*κ* = {degree}, first layer larger, start at 0.01: time over the leading term"),
            time(degree, 1.6, 0.4, 0.0, start) / silent,
            1.0,
            0.01,
        );
        let rest = |start: f64| time(degree, 0.4, 1.6, 0.0, start) + 2.0 * (k - 2.0) / charge * start.ln();
        add(
            format!("*κ* = {degree}, output weight larger: time minus the leading term, change from the start 0.001 to 0.0001"),
            rest(1e-4) - rest(1e-3),
            0.0,
            0.01,
        );
        for (name, first, last) in [("first layer", 1.6, 0.4), ("output weight", 0.4, 1.6)] {
            let start = 1e-3f64;
            let ratio = f64::sqrt(last / first);
            let leading = ((first - last) / 0.8f64).exp() * start.powi(2 - degree) / (k * (k - 2.0) * c * ratio);
            add(
                format!("*κ* = {degree}, {name} larger, weight decay 0.2, start at 0.001: time over the leading term"),
                time(degree, first, last, 0.2, start) / leading,
                1.0,
                0.01,
            );
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_coefficient_is_that_of_the_statement() {
        // The square for degree four is 0.0066, and 1/√(48π) is the coefficient itself.
        assert!((coefficient(4) - (48.0 * PI).sqrt().recip()).abs() < 1e-15);
        assert!((coefficient(4).powi(2) - 0.0066).abs() < 5e-5);
        assert!((coefficient(6) - 3.0 / (1440.0 * PI).sqrt()).abs() < 1e-15);
    }
}
