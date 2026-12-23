//! Paths of training whose dimension grows with the time and the digits like the bound from complex times.

use std::f64::consts::PI;

use dlt_figures::rng::Rng;

use crate::predictive_numbers::eigen;
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "training-paths-with-many-dimensions",
    title: "Paths of gradient flow whose dimension grows as fast as the bound allows",
    method: "Three paths of gradient flow. The first is that of the loss (7) of the theorem with δ = *G* = 1, β = 0.5 and \
             100 circles, up to the time 60, solved by the method of Runge and Kutta with the step 0.02 from the gradient. \
             The velocity is also evaluated at 20000 random complex points whose distance from the path is below one. The \
             dimension at an accuracy is the number of principal components that span a subspace from which none of 3001 \
             points of the path is farther away, with one more for the clock. The second is the diagonal linear network \
             whose squared weights reach half of their limit at the times of a grid of the spacing 0.05. For the accuracy \
             10⁻⁴ in the largest change of a weight, the number of dimensions that it needs at least follows from the \
             eigenvalues of the products of its changes over times of the length 0.64. The third is linear least squares \
             with 121 eigenvalues that are evenly spaced on the logarithmic scale from 10⁻⁶ to 1 and a start at the \
             distance one from the limit with equal components.",
    file: file!(),
    run,
};

const BETA: f64 = 0.5;
const TIME: f64 = 60.0;
const CIRCLES: usize = 100;

/// The loss (7) of the theorem: a clock and circles.
struct Clock {
    /// The frequency and the radius of each circle.
    circles: Vec<(f64, f64)>,
    speed: f64,
}

impl Clock {
    fn new() -> Clock {
        let speed = 1.0 / (1.0 + BETA);
        let way = speed * TIME;
        let size = (9.0 * BETA.powi(7) / (16.0 * way)).sqrt();
        let circles = (1..=CIRCLES)
            .map(|k| {
                let frequency = 2.0 * PI * k as f64 / way;
                (frequency, size * (-(1.0 + BETA) * frequency).exp())
            })
            .collect();
        Clock { circles, speed }
    }

    /// Minus the gradient of the loss. The first weight is the clock, then come the pairs.
    fn velocity(&self, state: &[f64]) -> Vec<f64> {
        let mut velocity = vec![1.0; state.len()];
        for (i, &(frequency, radius)) in self.circles.iter().enumerate() {
            let (sin, cos) = (frequency * state[0]).sin_cos();
            let (x, y) = (state[2 * i + 1], state[2 * i + 2]);
            velocity[0] += (frequency * radius).powi(2) - frequency * frequency * radius * (y * sin + x * cos);
            velocity[2 * i + 1] = -frequency * radius * sin;
            velocity[2 * i + 2] = frequency * radius * cos;
        }
        velocity.iter_mut().for_each(|v| *v *= self.speed);
        velocity
    }

    /// The size of the velocity at the point of the path at the time `time` moved by a complex vector.
    fn speed_near(&self, time: f64, shift: &[(f64, f64)]) -> f64 {
        let clock = self.speed * time;
        let (re, im) = (clock + shift[0].0, shift[0].1);
        let mut first = (1.0, 0.0);
        let mut rest = 0.0;
        for (i, &(frequency, radius)) in self.circles.iter().enumerate() {
            let (sin, cos) = (frequency * re).sin_cos();
            let (sinh, cosh) = ((frequency * im).sinh(), (frequency * im).cosh());
            let (sin, cos) = ((sin * cosh, cos * sinh), (cos * cosh, -sin * sinh));
            let (old_sin, old_cos) = (frequency * clock).sin_cos();
            let x = (radius * old_cos + shift[2 * i + 1].0, shift[2 * i + 1].1);
            let y = (radius * old_sin + shift[2 * i + 2].0, shift[2 * i + 2].1);
            let factor = frequency * frequency * radius;
            first.0 += factor * radius - factor * (y.0 * sin.0 - y.1 * sin.1 + x.0 * cos.0 - x.1 * cos.1);
            first.1 -= factor * (y.0 * sin.1 + y.1 * sin.0 + x.0 * cos.1 + x.1 * cos.0);
            rest += (frequency * radius).powi(2) * (sin.0 * sin.0 + sin.1 * sin.1 + cos.0 * cos.0 + cos.1 * cos.1);
        }
        self.speed * (first.0 * first.0 + first.1 * first.1 + rest).sqrt()
    }

    /// Points of the path, computed from the gradient.
    fn path(&self, count: usize) -> Vec<Vec<f64>> {
        let steps = (TIME / 0.02).round() as usize;
        let step = TIME / steps as f64;
        let mut state = vec![0.0; 2 * CIRCLES + 1];
        for (i, circle) in self.circles.iter().enumerate() {
            state[2 * i + 1] = circle.1;
        }
        let mut points = vec![state.clone()];
        let every = steps / (count - 1);
        for i in 1..=steps {
            let ahead = |v: &[f64], factor: f64| -> Vec<f64> { state.iter().zip(v).map(|(x, v)| x + factor * step * v).collect() };
            let k1 = self.velocity(&state);
            let k2 = self.velocity(&ahead(&k1, 0.5));
            let k3 = self.velocity(&ahead(&k2, 0.5));
            let k4 = self.velocity(&ahead(&k3, 1.0));
            for (j, x) in state.iter_mut().enumerate() {
                *x += step / 6.0 * (k1[j] + 2.0 * (k2[j] + k3[j]) + k4[j]);
            }
            if i % every == 0 {
                points.push(state.clone());
            }
        }
        points
    }
}

/// For each accuracy the number of principal components that keep every point within it.
fn dimensions(points: &[Vec<f64>], accuracies: &[f64]) -> Vec<usize> {
    let (count, size) = (points.len() as f64, points[0].len());
    let mean: Vec<f64> = (0..size).map(|i| points.iter().map(|p| p[i]).sum::<f64>() / count).collect();
    let centred: Vec<Vec<f64>> = points.iter().map(|p| p.iter().zip(&mean).map(|(p, m)| p - m).collect()).collect();
    let covariance: Vec<Vec<f64>> = (0..size)
        .map(|i| {
            (0..size)
                .map(|j| centred.iter().map(|p| p[i] * p[j]).sum::<f64>() / count)
                .collect()
        })
        .collect();
    let (values, vectors) = eigen(covariance);
    let mut order: Vec<usize> = (0..size).collect();
    order.sort_by(|&i, &j| values[i].total_cmp(&values[j]));
    let mut rest = vec![0f64; points.len()];
    let mut farthest = Vec::new();
    for &k in &order {
        for (rest, point) in rest.iter_mut().zip(&centred) {
            *rest += point.iter().zip(&vectors[k]).map(|(p, v)| p * v).sum::<f64>().powi(2);
        }
        farthest.push(rest.iter().fold(0.0, |a: f64, &b| a.max(b)).sqrt());
    }
    accuracies
        .iter()
        .map(|accuracy| size - farthest.iter().take_while(|&far| far <= accuracy).count())
        .collect()
}

/// The upper bound (1) and the lower bound (2) for the loss with a clock.
fn bounds(accuracy: f64) -> (f64, f64) {
    let upper = (TIME / PI + 0.38) * ((TIME + 2.0) / accuracy).ln();
    let lower = TIME / (PI * (1.0 + BETA).powi(2)) * (0.14 * BETA.powf(3.5) / accuracy).ln() - 3.0;
    (upper.ceil(), lower.ceil())
}

/// The number of dimensions that the diagonal network needs at least up to a time, and the least
/// eigenvalue of the products of its changes, divided by the bound of the proof.
fn diagonal(time: f64, accuracy: f64, distance: f64) -> (usize, f64) {
    let changes = (time / distance).floor() as usize;
    let beyond = PI * PI / (2.0 * distance) + 0.5 * (changes as f64).ln();
    let spacing = 0.05;
    let weight = |z: f64| (1.0 + (2.0 * z).exp()).powf(-0.5);
    let grid: Vec<f64> = (0..=((time + 2.0 * beyond) / spacing) as usize)
        .map(|i| i as f64 * spacing - beyond)
        .collect();
    let rows: Vec<Vec<f64>> = (0..changes)
        .map(|j| {
            let start = j as f64 * distance;
            grid.iter().map(|t| weight(t - start - distance) - weight(t - start)).collect()
        })
        .collect();
    let products: Vec<Vec<f64>> = rows
        .iter()
        .map(|a| rows.iter().map(|b| a.iter().zip(b).map(|(a, b)| a * b).sum()).collect())
        .collect();
    let (mut values, _) = eigen(products);
    values.sort_by(f64::total_cmp);
    let limit = 4.0 * accuracy * accuracy * (changes * grid.len()) as f64;
    let mut sum = 0.0;
    let free = values
        .iter()
        .take_while(|&&value| {
            sum += value;
            sum <= limit
        })
        .count();
    (changes - free, values[0] * spacing / (7.0 * (-PI * PI / distance).exp()))
}

/// The upper bound of part 2 with the best strip.
fn diagonal_bound(time: f64, accuracy: f64) -> f64 {
    (1..780)
        .map(|i| {
            let alpha = f64::from(i) * 1e-3;
            let length = PI * time / (PI - 2.0 * alpha) + 4f64.ln();
            (2.0 / (PI * PI) * length * (2.0 / (accuracy * (2.0 * alpha).sin().sqrt())).ln()).ceil()
        })
        .fold(f64::INFINITY, f64::min)
}

/// The path of linear least squares with evenly spaced logarithms of the eigenvalues.
fn least_squares(count: usize, ratio: f64) -> Vec<Vec<f64>> {
    let part = 1.0 / (count as f64).sqrt();
    (0..=600)
        .map(|i| {
            let time = if i == 0 {
                0.0
            } else {
                1e-2 * (1e3 * ratio).powf(f64::from(i - 1) / 599.0)
            };
            (0..count)
                .map(|j| part * (-time * ratio.powf(-(j as f64) / (count - 1) as f64)).exp())
                .collect()
        })
        .collect()
}

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut add = |name: String, value: f64, expected: Expected| findings.push(Finding { name, value, expected });
    let clock = Clock::new();
    let points = clock.path(3001);
    let last = points.last().map_or(f64::INFINITY, |p| (p[0] - clock.speed * TIME).abs());
    add(
        "loss with a clock: error of the clock at the end".into(),
        last,
        Expected::AtMost(1e-9),
    );
    let mut rng = Rng::new(5);
    let largest = (0..20000)
        .map(|i| {
            // Half of the points are moved mostly in the direction of an imaginary clock, where the velocity is largest.
            let mut shift: Vec<(f64, f64)> = (0..=2 * CIRCLES).map(|_| (rng.normal(), rng.normal())).collect();
            if i % 2 == 0 {
                shift[0].1 *= 60.0;
            }
            let size = shift.iter().map(|z| z.0 * z.0 + z.1 * z.1).sum::<f64>().sqrt() / 0.9999;
            shift.iter_mut().for_each(|z| *z = (z.0 / size, z.1 / size));
            clock.speed_near(rng.uniform() * TIME, &shift)
        })
        .fold(0.0, f64::max);
    add(
        "loss with a clock: largest velocity at complex points near the path, of 1".into(),
        largest,
        Expected::AtMost(1.0),
    );
    let circles: Vec<Vec<f64>> = points.iter().map(|p| p[1..].to_vec()).collect();
    let digits = [3, 4, 5, 6, 7];
    let accuracies = digits.map(|d| 10f64.powi(-d));
    for ((digits, accuracy), dimension) in digits.iter().zip(&accuracies).zip(dimensions(&circles, &accuracies)) {
        let (upper, lower) = bounds(*accuracy);
        let value = dimension as f64 + 1.0;
        add(
            format!("loss with a clock, {digits} digits: dimensions of the path, at most {upper}"),
            value,
            Expected::AtMost(upper),
        );
        add(
            format!(
                "loss with a clock, {digits} digits: dimensions of the path, at least {}",
                lower.max(0.0)
            ),
            value,
            Expected::AtLeast(lower),
        );
    }
    for time in [20.0, 40.0, 80.0] {
        let (needed, least) = diagonal(time, 1e-4, 0.64);
        let upper = diagonal_bound(time, 1e-4);
        add(
            format!("diagonal network up to the time {time}: dimensions that are needed at least at the accuracy 10⁻⁴, at most {upper}"),
            needed as f64,
            Expected::AtMost(upper),
        );
        add(
            format!("diagonal network up to the time {time}: the same number divided by the time"),
            needed as f64 / time,
            Expected::Near { value: 1.3, within: 0.15 },
        );
        add(
            format!("diagonal network up to the time {time}: least eigenvalue divided by the bound of the proof"),
            least,
            Expected::AtLeast(1.0),
        );
    }
    let path = least_squares(121, 1e6);
    for (accuracy, dimension) in [1e-2f64, 1e-4].iter().zip(dimensions(&path, &[1e-2, 1e-4])) {
        let upper = (2.0 / (PI * PI) * 4e6f64.ln() * (2.0 / accuracy).ln()).ceil();
        add(
            format!("linear least squares, condition number 10⁶, accuracy {accuracy}: dimensions of the path, at most {upper}"),
            dimension as f64,
            Expected::AtMost(upper),
        );
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_velocity_is_minus_the_gradient_and_agrees_with_its_complex_form() {
        let clock = Clock::new();
        let energy: f64 = clock.circles.iter().map(|(f, r)| (f * r).powi(2)).sum();
        let loss = |state: &[f64]| -> f64 {
            let pairs = clock.circles.iter().enumerate().map(|(i, &(f, r))| {
                let (sin, cos) = (f * state[0]).sin_cos();
                f * r * (state[2 * i + 2] * cos - state[2 * i + 1] * sin)
            });
            -clock.speed * ((1.0 + energy) * state[0] + pairs.sum::<f64>())
        };
        let mut state: Vec<f64> = vec![0.3; 2 * CIRCLES + 1];
        state[4] = -0.7;
        let velocity = clock.velocity(&state);
        for i in 0..5 {
            let (mut up, mut down) = (state.clone(), state.clone());
            up[i] += 1e-5;
            down[i] -= 1e-5;
            assert!((velocity[i] + (loss(&up) - loss(&down)) / 2e-5).abs() < 1e-8);
        }
        // The point of the path at the time zero is the start of the circles.
        let shift: Vec<(f64, f64)> = state
            .iter()
            .enumerate()
            .map(|(i, x)| (x - if i % 2 == 1 { clock.circles[i / 2].1 } else { 0.0 }, 0.0))
            .collect();
        let size = velocity.iter().map(|v| v * v).sum::<f64>().sqrt();
        assert!((clock.speed_near(0.0, &shift) - size).abs() < 1e-12);
    }

    #[test]
    fn a_circle_has_two_dimensions_until_it_is_smaller_than_the_accuracy() {
        let circle: Vec<Vec<f64>> = (0..64)
            .map(|i| {
                let angle = PI * f64::from(i) / 32.0;
                vec![0.1 * angle.cos(), 3.0, 0.1 * angle.sin()]
            })
            .collect();
        assert_eq!(dimensions(&circle, &[0.05, 0.1001]), [2, 0]);
    }
}
