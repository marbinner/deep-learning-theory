//! A probe observed while training on a chain of overlapping examples.
//!
//! The different assignments to the two probe edges have identical training
//! dynamics. Integrate this common trajectory once and evaluate both outputs.

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "polynomial-probe-delay",
    title: "When do the two probe predictions differ by more than 0.01?",
    method: "Use the degree-14 activation and sparse network of the linked result, with \
             2, 4, 8 and 16 main examples. All earlier units start at (1, 1, C) for \
             readout, main and auxiliary weights, with C the activation maximum's \
             location between 2 and 3. The two final readouts and the extra edge \
             start at zero, both final main weights at 1.5. Swap probe weights 0 and C. \
             Run unit-speed gradient flow on half the summed squared residuals by \
             classical fourth-order Runge–Kutta with steps 0.005 and 0.0025. Stop at \
             loss below 1e-15 or time 125. Record the first grid time the second unit \
             gives a probe output more than 0.01 above the first, with no interpolation. \
             Compare the fine grid with the coarse one and check both stopping gaps.",
    file: file!(),
    run,
};

const OVERLAP: f64 = 2.0 / 3.0;
const fn square(x: f64) -> f64 {
    x * x
}
const fn sixth(x: f64) -> f64 {
    let z = x * x * x;
    z * z
}
const fn base(x: f64) -> f64 {
    square(x) * (x - 1.) * square(x + OVERLAP) * square(x + 2. * OVERLAP) * (3. - x)
}
const D: f64 = (base(1.5) + base(-1.)) / (-729. * base(-1.) - base(1.5) / 64.);
const SCALE: f64 = base(1.5) * (1. + D / 64.);
fn phi(x: f64) -> f64 {
    base(x) * (1. + D * sixth(2. - x)) / SCALE
}
// Logarithmic derivative used only away from roots.
fn slope(x: f64) -> f64 {
    let h = 2. - x;
    phi(x)
        * (2. / x + 1. / (x - 1.) + 2. / (x + OVERLAP) + 2. / (x + 2. * OVERLAP)
            - 1. / (3. - x)
            - 6. * D * h * square(h * h) / (1. + D * sixth(h)))
}
fn peak() -> f64 {
    let (mut l, mut r) = (2., 2.99);
    for _ in 0..60 {
        let mid = 0.5 * (l + r);
        if slope(mid) > 0. {
            l = mid;
        } else {
            r = mid;
        }
    }
    0.5 * (l + r)
}
// The responses on the unit's own example and on the next one, and
// derivatives with respect to the hidden displacement t.
fn transfer(t: f64) -> [f64; 4] {
    // Factored evaluation avoids subtracting one from a number rounded to one.
    let u = 1. + t;
    let v = 1. - t;
    let u1 = u + OVERLAP;
    let u2 = u + 2. * OVERLAP;
    let q = OVERLAP * u;
    let g = 2. + q;
    let h = 1. + D * sixth(v);
    let p = 1. + D * sixth(g);
    let gain = square(u) * square(u1) * square(u2) * (2. - t) * h / SCALE;
    let gain_slope = gain * (2. / u + 2. / u1 + 2. / u2 - 1. / (2. - t) - 6. * D * v * square(v * v) / h);
    let amp = sixth(OVERLAP) * square(u) * (1. + q) * (3. + q) * p / SCALE;
    let der = amp * (2. / u + OVERLAP / (1. + q) + OVERLAP / (3. + q) + 6. * OVERLAP * D * g * square(g * g) / p);
    [
        t * gain,
        gain + t * gain_slope,
        amp * square(t * v),
        der * square(t * v) + 2. * amp * t * v * (1. - 2. * t),
    ]
}
struct System {
    k: f64,
    s: usize,
}
impl System {
    fn init(s: usize) -> (Self, Vec<f64>) {
        let z = Self { s, k: phi(peak()) };
        let mut x = vec![0.; 2 * s + 2];
        x[2 * s] = 1.5;
        x[2 * s + 1] = 1.5;
        (z, x)
    }
    // State pairs (w_i - 1, a_i - 1) are followed by the two final readouts
    // and the two final preactivations. The second preactivation is a sum of
    // two live parameters. Its gradient flow therefore carries a factor two.
    // At the auxiliary input the activation is stationary, so its input
    // weight stays at the maximizer and its value k is constant.
    fn field(&self, x: &[f64], dx: &mut [f64]) -> f64 {
        let n = self.s - 1;
        let mut loss = 0.;
        let mut incoming = 1.;
        let (mut d, mut g) = (0., 0.);
        for i in 0..n {
            let t = x[2 * i];
            let u = x[2 * i + 1];
            let a = 1. + u;
            let [p, dp, h, dh] = transfer(t);
            let r = incoming - a * p;
            loss += r * r + square(self.k * u);
            if i > 0 {
                dx[2 * i - 2] -= d * r;
                dx[2 * i - 1] -= g * r;
            }
            dx[2 * i] = a * dp * r;
            dx[2 * i + 1] = p * r - self.k * self.k * u;
            incoming = a * h;
            d = a * dh;
            g = h;
        }
        let j = 2 * n;
        let r = incoming - x[j] * phi(x[j + 2]) - x[j + 1] * phi(x[j + 3]);
        loss += r * r;
        dx[j - 2] -= d * r;
        dx[j - 1] -= g * r;
        for u in 0..2 {
            dx[j + u] = phi(x[j + u + 2]) * r;
            dx[j + u + 2] = (u + 1) as f64 * x[j + u] * slope(x[j + u + 2]) * r;
        }
        loss * 0.5
    }
    fn gap(&self, x: &[f64]) -> f64 {
        let j = 2 * (self.s - 1);
        self.k * (x[j + 1] - x[j])
    }
}
struct Measurement {
    first: f64,
    gap: f64,
    loss: f64,
}

fn flow(s: usize, steps_per_unit: usize) -> Measurement {
    let h = 1.0 / steps_per_unit as f64;
    let (sys, mut x) = System::init(s);
    let n = x.len();
    let mut y = x.clone();
    let mut a = x.clone();
    let mut b = x.clone();
    let mut c = x.clone();
    let mut d = x.clone();
    let mut first = f64::INFINITY;
    let limit = 125 * steps_per_unit;
    for iter in 0..=limit {
        let gap = sys.gap(&x);
        if gap > 0.01 && first.is_infinite() {
            first = iter as f64 * h;
        }
        let loss = sys.field(&x, &mut a);
        if loss < 1e-15 || iter == limit {
            return Measurement { first, gap, loss };
        }
        for i in 0..n {
            y[i] = x[i] + h * 0.5 * a[i]
        }
        sys.field(&y, &mut b);
        for i in 0..n {
            y[i] = x[i] + h * 0.5 * b[i]
        }
        sys.field(&y, &mut c);
        for i in 0..n {
            y[i] = x[i] + h * c[i]
        }
        sys.field(&y, &mut d);
        for i in 0..n {
            x[i] += h / 6. * (a[i] + 2. * b[i] + 2. * c[i] + d[i])
        }
    }
    unreachable!()
}

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    for (s, expected) in [(2, 0.44), (4, 2.165), (8, 11.38), (16, 77.1775)] {
        let coarse = flow(s, 200);
        let fine = flow(s, 400);
        let mut add = |description: &str, value, expected| {
            findings.push(Finding {
                name: format!("{s} main examples, {description}"),
                value,
                expected,
            })
        };
        add(
            "first gap above 0.01 on fine grid",
            fine.first,
            Expected::Near {
                value: expected,
                within: 1e-6,
            },
        );
        add(
            "absolute change in first time",
            (fine.first - coarse.first).abs(),
            Expected::AtMost(0.00251),
        );
        for (name, out) in [("coarse", coarse), ("fine", fine)] {
            add(
                &format!("stopping gap on {name} grid"),
                out.gap,
                Expected::Near {
                    value: 0.5084562,
                    within: 1e-6,
                },
            );
            add(&format!("stopping loss on {name} grid"), out.loss, Expected::AtMost(1e-15));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responses_on_both_rows_follow_the_activation() {
        assert!(slope(peak()).abs() < 1e-10);
        assert!(phi(peak()) > 10.);
        assert!((phi(1.5) - 1.).abs() < 1e-13 && (phi(-1.) + 1.).abs() < 1e-13);
        for i in 0..=128 {
            let t = i as f64 / 128.;
            let [p, dp, q, dq] = transfer(t);
            assert!((p - phi(1. + t)).abs() < 1e-12);
            assert!((q + phi(-OVERLAP * (1. + t))).abs() < 1e-12);
            let h = 1e-6;
            let signed = |t| -phi(-OVERLAP * (1. + t));
            assert!((dp - (phi(1. + t + h) - phi(1. + t - h)) / (2. * h)).abs() < 1e-7);
            assert!((dq - (signed(t + h) - signed(t - h)) / (2. * h)).abs() < 1e-7);
            assert!(dp > 0. && (0.0..2.6).contains(&q));
        }
    }

    // Compute the loss from the original two weights of the last unit.
    // The reduced equations must give the sum of the two corresponding
    // updates, including for a state far from the initial one.
    fn direct_loss(x: &[f64]) -> f64 {
        let a = 1. + x[1];
        let b = 1. + x[3];
        let one = 1. + x[0];
        let two = 1. + x[2];
        let target = phi(peak());
        let predictions = [
            a * phi(one) - 1.,
            a * phi(-OVERLAP * one) + b * phi(two),
            b * phi(-OVERLAP * two) + x[4] * phi(x[6]) + x[5] * phi(x[7] + x[8]),
            a * target - target,
            b * target - target,
        ];
        0.5 * predictions.into_iter().map(square).sum::<f64>()
    }

    #[test]
    fn vector_field_agrees_with_full_parameter_loss() {
        let (system, mut x) = System::init(3);
        let mut full = [0.28, -0.01, 0.19, 0.02, 0.15, 0.09, 1.55, 1.57, 0.07];
        x.copy_from_slice(&full[..8]);
        x[7] += full[8];
        let mut dx = vec![0.; 8];
        let loss = system.field(&x, &mut dx);
        assert!((direct_loss(&full) - loss).abs() < 1e-12);
        let mut negative = [0.; 9];
        for (i, change) in negative.iter_mut().enumerate() {
            let v = full[i];
            let h = 1e-6;
            full[i] = v - h;
            let left = direct_loss(&full);
            full[i] = v + h;
            let right = direct_loss(&full);
            full[i] = v;
            *change = (left - right) / (2. * h);
        }
        negative[7] += negative[8];
        for (actual, reference) in dx.iter().zip(negative) {
            assert!((actual - reference).abs() < 1e-7);
        }
    }
}
