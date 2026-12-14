//! Change the geometry and labels while retaining the same four training examples
//! and a paired Gaussian draw. The forecast only sees unscaled starting weights.
use super::{
    Unit, adam,
    sequence::{Event, recursive::Sequence},
    squared_norm,
};

pub const CASES: [&str; 5] = ["regular", "shape", "labels", "both", "shift"];
pub const LEVELS: Unit = [0.46, 0.33, 0.19, 0.06];
const LIMIT: f64 = 12.;
const RADIUS: f64 = 1024.;

#[derive(Clone, Copy)]
pub struct Data {
    x: [[f64; 3]; 4],
    y: Unit,
    // Positive coefficients of the linear relation among the four inputs.
    weights: Unit,
    max_norm: f64,
}

impl Data {
    pub fn new(name: &str) -> Self {
        assert!(CASES.contains(&name));
        let shift = if name == "shift" { 0.12 } else { 0. };
        let x = [[1., 1., 1.], [1., -1., -1.], [-1., 1., -1.], [-1., -1., 1.]].map(|v| {
            let [a, b, c] = v.map(|x| (x + shift) / 3_f64.sqrt());
            match name {
                "regular" | "labels" => [a, b, c],
                _ => [1.07 * a + 0.04 * b, 0.96 * b - 0.03 * c, 0.98 * c],
            }
        });
        let max_norm = x.iter().map(|v| v.iter().map(|x| x * x).sum::<f64>().sqrt()).fold(0., f64::max);
        let y = match name {
            "regular" | "shape" => [1.; 4],
            _ => [1.09, 0.93, 1.04, 0.94],
        };
        Self {
            x,
            y,
            weights: [1. - 3. * shift, 1. + shift, 1. + shift, 1. + shift],
            max_norm,
        }
    }

    /// Solve u²(y + b u³) = c for the magnitude of a negative projection
    /// relative to the positive one. Its contribution is −b u³.
    pub fn first_residual(&self, vertex: usize) -> Unit {
        let ratios = |b: f64| -> Unit {
            std::array::from_fn(|i| {
                if i == vertex {
                    return 0.;
                }
                let c = (self.y[vertex] - b) * self.weights[i] / self.weights[vertex];
                let (mut lo, mut hi) = (0., (c / self.y[i]).sqrt());
                for _ in 0..50 {
                    let u = (lo + hi) / 2.;
                    if u * u * (self.y[i] + b * u.powi(3)) < c {
                        lo = u;
                    } else {
                        hi = u;
                    }
                }
                (lo + hi) / 2.
            })
        };
        let total = |b| ratios(b).iter().zip(self.weights).map(|(u, w)| u * w).sum::<f64>();
        let (mut lo, mut hi) = (0., self.y[vertex]);
        assert!(total(lo) > self.weights[vertex]);
        for _ in 0..52 {
            let b = (lo + hi) / 2.;
            if total(b) > self.weights[vertex] {
                lo = b;
            } else {
                hi = b;
            }
        }
        let b = (lo + hi) / 2.;
        let u = ratios(b);
        std::array::from_fn(|i| if i == vertex { self.y[i] - b } else { self.y[i] + b * u[i].powi(3) })
    }

    fn products(&self, [_, a, b, c]: Unit) -> Unit {
        self.x.map(|x| a * x[0] + b * x[1] + c * x[2])
    }

    fn predictions(&self, q: Unit) -> Unit {
        self.products(q).map(|z| q[0] * adam::activation(z))
    }

    fn residual(&self, units: &[Unit]) -> Unit {
        let mut r = self.y;
        for &q in units {
            let p = self.predictions(q);
            for i in 0..4 {
                r[i] -= p[i];
            }
        }
        r
    }

    fn peak(&self, q: Unit) -> usize {
        let p = self.products(q).map(|z| q[0] * z);
        (0..4).max_by(|&i, &j| p[i].total_cmp(&p[j])).unwrap()
    }

    fn velocity<const LEADING: bool>(&self, q: Unit, r: Unit) -> Unit {
        let mut v = [0.; 4];
        for (i, z) in self.products(q).into_iter().enumerate() {
            let (value, slope) = if LEADING {
                (z.powi(3), 3. * z * z)
            } else {
                let t = z.tanh();
                (z * z * t, 2. * z * t + z * z * (1. - t * t))
            };
            v[0] += r[i] * value / 4.;
            let c = q[0] * r[i] * slope / 4.;
            for k in 0..3 {
                v[k + 1] += c * self.x[i][k];
            }
        }
        v
    }

    fn until(&self, mut q: Unit, r: Unit, mut time: f64, stop: f64, step: f64) -> (Unit, f64) {
        while time < stop && squared_norm(&q) < RADIUS * RADIUS {
            let dt = (step / squared_norm(&q)).min(stop - time);
            assert!(time + dt > time);
            let mut stage = q;
            let mut sum = q;
            for (h, k) in [(0.5, 1.), (0.5, 2.), (1., 2.), (0., 1.)] {
                let v = self.velocity::<true>(stage, r);
                sum = std::array::from_fn(|i| sum[i] + k * dt * v[i] / 6.);
                stage = std::array::from_fn(|i| q[i] + h * dt * v[i]);
            }
            q = sum;
            time += dt;
        }
        (q, time)
    }

    /// Compare the geometry-dependent switch with reusing the unit-label
    /// regular tetrahedron residuals. Both rules use the actual initial field.
    pub fn forecast(&self, start: &[Unit], rule: Rule) -> Sequence {
        self.predict(start, rule, 0.04)
    }

    fn predict(&self, start: &[Unit], rule: Rule, step: f64) -> Sequence {
        let mut live: Vec<_> = start.iter().copied().enumerate().collect();
        let mut out = [None; 4];
        let mut covered = [false; 4];
        let mut r = self.y;
        let mut time = 0.;
        for (stage, slot) in out.iter_mut().enumerate() {
            let mut end = LIMIT;
            for &(neuron, q) in &live {
                let (next, t) = self.until(q, r, time, end, step);
                if t < end && squared_norm(&next) >= RADIUS * RADIUS {
                    *slot = Some(Event {
                        time: t,
                        neuron,
                        vertex: self.peak(next),
                    });
                    end = t;
                }
            }
            let Some(e) = *slot else { break };
            if stage == 3 || covered[e.vertex] {
                break;
            }
            covered[e.vertex] = true;
            live.retain(|&(i, _)| i != e.neuron);
            for (_, q) in &mut live {
                let (at, t) = self.until(*q, r, time, end, step);
                assert!(t >= end && squared_norm(&at) < RADIUS * RADIUS, "unresolved arrival tie");
                *q = at;
            }
            time = end;
            r = match (stage, rule) {
                (0, Rule::Regular) => covered.map(|used| if used { 7. / 61. } else { 63. / 61. }),
                (0, Rule::Centered) => Self { weights: [1.; 4], ..*self }.first_residual(e.vertex),
                (0, Rule::Weighted) => self.first_residual(e.vertex),
                _ => std::array::from_fn(|i| {
                    if covered[i] {
                        0.
                    } else if rule == Rule::Regular {
                        1.
                    } else {
                        self.y[i]
                    }
                }),
            };
        }
        out
    }

    fn rate(&self, units: &[Unit]) -> f64 {
        let mut bound = 0_f64;
        let mut slope = 0.;
        let l = self.max_norm;
        for &q in units {
            let z = q[1..].iter().map(|x| x * x).sum::<f64>().sqrt() * l;
            bound = bound.max(l * z * z).max(l * l * q[0].abs() * z);
            slope += adam::activation(z).powi(2) + (l * q[0] * adam::derivative(z)).powi(2);
        }
        bound.max(slope / 4.)
    }

    fn step(&self, start: &[Unit], stage: &mut [Unit], sum: &mut [Unit], dt: f64) {
        stage.copy_from_slice(start);
        sum.copy_from_slice(start);
        for (h, k) in [(0.5, 1.), (0.5, 2.), (1., 2.), (0., 1.)] {
            let r = self.residual(stage);
            for ((q, x), s) in start.iter().zip(&mut *stage).zip(&mut *sum) {
                let v = self.velocity::<false>(*x, r);
                for i in 0..4 {
                    s[i] += k * dt * v[i] / 6.;
                    x[i] = q[i] + h * dt * v[i];
                }
            }
        }
    }

    /// Track the full flow. Neither the stops nor the measurement mask make
    /// use of a forecast. The snapshot is taken 0.08 scaled units after drop one.
    pub fn train(&self, start: &[Unit], scale: f64, step: f64) -> Observation {
        assert!(start.len() >= 4 && scale > 0. && step > 0.);
        let mut units: Vec<_> = start.iter().map(|q| q.map(|x| x * scale)).collect();
        let mut stage = units.clone();
        let mut next = units.clone();
        let mut selected = vec![false; units.len()];
        let mut obs = Observation {
            events: [None; 4],
            snapshot: None,
        };
        let mut t = 0.;
        let mut count = 0;
        let mut probe = f64::INFINITY;
        let limit = LIMIT / scale.powi(2);
        let loss = |u: &[Unit]| squared_norm(&self.residual(u)) / 8.;
        assert!(loss(&units) > LEVELS[0]);
        for _ in 0..100_000_000 {
            let dt = (step / self.rate(&units)).min(limit.min(probe) - t);
            self.step(&units, &mut stage, &mut next, dt);
            let value = loss(&next);
            assert!(value.is_finite());
            if value <= LEVELS[count] {
                let (mut lo, mut hi) = (0., dt);
                for _ in 0..28 {
                    let mid = (lo + hi) / 2.;
                    self.step(&units, &mut stage, &mut next, mid);
                    if loss(&next) <= LEVELS[count] {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                self.step(&units, &mut stage, &mut next, hi);
                t += hi;
                let (neuron, _) = next
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !selected[*i])
                    .map(|(i, &q)| (i, squared_norm(&self.predictions(q))))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                selected[neuron] = true;
                obs.events[count] = Some(Event {
                    neuron,
                    vertex: self.peak(next[neuron]),
                    time: t * scale.powi(2),
                });
                count += 1;
                probe = if count == 1 { t + 0.08 / scale.powi(2) } else { f64::INFINITY };
            } else {
                t += dt;
                if t >= probe {
                    obs.snapshot = Some(self.residual(&next));
                    probe = f64::INFINITY;
                }
            }
            std::mem::swap(&mut units, &mut next);
            if count == 4 || t >= limit {
                return obs;
            }
        }
        panic!("step limit reached at scaled time {}", t * scale.powi(2));
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Rule {
    Regular,
    Centered,
    Weighted,
}
pub struct Observation {
    pub events: Sequence,
    pub snapshot: Option<Unit>,
}

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-deformed-tetrahedron",
    title: "Predicting four neuron choices after changing the labels and the shape",
    file: file!(),
    method: "Pair 12-neuron standard Gaussian starts (output first, seeds 605–608 for the main pairs, seed 633 for a separate failure check) on the sign triples +++, +--, -+-, --+ divided by √3 and on their images under the matrix with rows (1.07,0.04,0), (0,0.96,−0.03), (0,0,0.98). Labels are (1.09,0.93,1.04,0.94). Train both layers at scale 0.05 with no biases, summing a z² tanh(z), z = w·x, under half mean squared loss. Use RK4 with step 0.6 divided by the maximum of l b², l² |a| b over neurons and the sum of φ(b)² + (l a φ′(b))² divided by four, with l the largest input norm, b = l ‖w‖ per neuron and φ(z) = z² tanh(z). Bisect crossings of 0.46, 0.33, 0.19 and 0.06 for 28 iterations, restarting at the upper end. Among previously unselected neurons take the largest norm of four predictions and its largest signed prediction's vertex. Stop at scaled time 12 or the fourth crossing. Sample the residual 0.08 scaled units after the first crossing if still before the second. Forecast independently by RK4 on the gradient of a times the sum of residual-weighted cubed projections divided by four from the unscaled starts, step 0.04 divided by squared neuron norm. At norm 1024 remove the earliest neuron, choose its peak, keep all other states and switch the residual. For peak j solve u_i²(y_i + B u_i³) = y_j − B with sum of u_i equal to one (50 bisections per ratio from zero to √((y_j − B)/y_i), 52 for B from zero to y_j). Use residuals y_j − B and y_i + B u_i³, then zero on covered vertices and labels elsewhere after later switches. The control starts with the same labels and inputs but switches as for unit labels. Pool squared relative errors of absolute scaled times over drops two through four, divide by 24 and take the square root for each rule. For seed 633 check how often the second observed peak repeats the first against the forecast and the largest absolute relative time error among all eight events.",
    run,
};

fn run() -> Vec<Finding> {
    let mut correct = 0;
    let mut errors = [0.; 2];
    let mut pairs = 0;
    let mut difference = 0_f64;
    for seed in 605..=608 {
        let start = super::gaussian(seed, 12);
        let mut snapshots = [None; 2];
        for (slot, name) in snapshots.iter_mut().zip(["labels", "both"]) {
            let data = Data::new(name);
            let observed = data.train(&start, 0.05, 0.6);
            let first = observed.events[0].unwrap();
            *slot = observed.snapshot.map(|r| (first.vertex, r));
            for (index, rule) in [Rule::Centered, Rule::Regular].into_iter().enumerate() {
                let mut matched = true;
                for (h, (prediction, actual)) in data.forecast(&start, rule).into_iter().zip(observed.events).enumerate() {
                    let prediction = prediction.expect("missing forecast before time limit");
                    let actual = actual.expect("missing crossing before time limit");
                    matched &= (prediction.neuron, prediction.vertex) == (actual.neuron, actual.vertex);
                    if h > 0 {
                        errors[index] += (prediction.time / actual.time - 1.).powi(2);
                    }
                }
                correct += usize::from(index == 0 && matched);
            }
        }
        if let [Some((i, r)), Some((j, s))] = snapshots
            && i == j
        {
            pairs += 1;
            for (a, b) in r.into_iter().zip(s) {
                difference = difference.max((a - b).abs());
            }
        }
    }
    // An observed failure of the identity readout despite accurate timing.
    let start = super::gaussian(633, 12);
    let mut repeats = 0;
    let mut worst = 0_f64;
    for name in ["labels", "both"] {
        let data = Data::new(name);
        let actual = data.train(&start, 0.05, 0.6).events.map(Option::unwrap);
        let predicted = data.forecast(&start, Rule::Centered).map(Option::unwrap);
        repeats += usize::from(
            actual[0].vertex == predicted[0].vertex && actual[0].vertex == actual[1].vertex && predicted[0].vertex != predicted[1].vertex,
        );
        for (p, a) in predicted.into_iter().zip(actual) {
            worst = worst.max((p.time / a.time - 1.).abs());
        }
    }
    let exact = |value| Expected::Near { value, within: 0. };
    let finding = |name: &str, value, expected| Finding {
        name: name.into(),
        value,
        expected,
    };
    vec![
        finding("All four neurons and peaks correct (of 8)", correct as f64, exact(8.)),
        finding(
            "RMS relative time error with actual labels",
            (errors[0] / 24.).sqrt(),
            Expected::AtMost(0.018),
        ),
        finding(
            "RMS relative time error with unit-label switches",
            (errors[1] / 24.).sqrt(),
            Expected::AtLeast(0.04),
        ),
        finding("Snapshot pairs with the same first peak", pairs as f64, exact(3.)),
        finding("Largest paired change in any residual", difference, Expected::AtMost(0.0005)),
        finding("Seed 633 runs repeating the first peak against forecast", repeats as f64, exact(2.)),
        finding("Seed 633 maximum absolute relative time error", worst, Expected::AtMost(0.01)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relation_and_first_switch() {
        for name in CASES {
            let data = Data::new(name);
            for k in 0..3 {
                let sum = data.x.iter().zip(data.weights).map(|(x, c)| x[k] * c).sum::<f64>();
                assert!(sum.abs() < 1e-14);
            }
            for j in 0..4 {
                let r = data.first_residual(j);
                let b = data.y[j] - r[j];
                let mut total = 0.;
                for i in 0..4 {
                    if data.y == [1.; 4] {
                        let expected = if i == j { 7. } else { 63. };
                        assert!((61. * r[i] - expected).abs() < 1e-12);
                    }
                    if i != j {
                        let u = ((r[i] - data.y[i]) / b).cbrt();
                        assert!((u * u * r[i] * data.weights[j] - r[j] * data.weights[i]).abs() < 1e-12);
                        total += u * data.weights[i];
                    }
                }
                assert!((total - data.weights[j]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn velocities_match_the_potential_and_negative_loss_gradients() {
        let d = Data::new("both");
        let units = super::super::gaussian(605, 3);
        let r = d.residual(&units);
        let q = units[0];
        let exact = d.velocity::<false>(q, r);
        let cubic = d.velocity::<true>(q, r);
        for i in 0..4 {
            let sample = |h: f64| {
                let mut x = units.clone();
                x[0][i] += h;
                let potential = x[0][0] * d.products(x[0]).iter().zip(r).map(|(z, a)| z.powi(3) * a).sum::<f64>() / 4.;
                (-squared_norm(&d.residual(&x)) / 8., potential)
            };
            let (a, b) = sample(1e-5);
            let (c, e) = sample(-1e-5);
            assert!(((a - c) / 2e-5 - exact[i]).abs() < 1e-7);
            assert!(((b - e) / 2e-5 - cubic[i]).abs() < 1e-7);
        }
    }

    #[test]
    fn halving_forecast_step_preserves_the_choices() {
        for seed in 605..=636 {
            let start = super::super::gaussian(seed, 12);
            for name in CASES {
                let data = Data::new(name);
                let coarse = data.forecast(&start, Rule::Weighted);
                let fine = data.predict(&start, Rule::Weighted, 0.02);
                for (a, b) in coarse.into_iter().zip(fine) {
                    let key = |e: Event| (e.neuron, e.vertex);
                    assert_eq!(a.map(key), b.map(key), "{seed} {name}");
                    if let (Some(x), Some(y)) = (a, b) {
                        assert!((x.time / y.time - 1.).abs() < 0.001);
                    }
                }
            }
        }
    }
}
