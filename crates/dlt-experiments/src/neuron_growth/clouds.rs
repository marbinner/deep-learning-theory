//! Test the first two growth events without identifying a feature with a data point.
//! The forecast fits one neuron in isolation. No measurement from the coupled
//! integration enters any forecast.
use super::{Unit, gaussian, squared_norm};
use dlt_figures::rng::Rng;

pub mod transfer;

const LIMIT: f64 = 6.;
const WIDTH: usize = 8;
const THRESHOLD: f64 = 0.05;
type Input = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Activation {
    Tanh,
    Cubic,
}
impl Activation {
    fn eval(self, z: f64) -> (f64, f64) {
        match self {
            Self::Cubic => (z * z * z, 3. * z * z),
            Self::Tanh => {
                let t = z.tanh();
                (z * z * t, 2. * z * t + z * z * (1. - t * t))
            }
        }
    }
}

fn project(q: Unit, x: Input) -> f64 {
    q[1] * x[0] + q[2] * x[1] + q[3] * x[2]
}
fn add(q: Unit, v: Unit, h: f64) -> Unit {
    std::array::from_fn(|k| q[k] + h * v[k])
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub time: f64,
    pub neuron: usize,
    q: Unit,
}
#[derive(Clone, Copy, Debug)]
pub struct Prediction {
    pub first: Option<Event>,
    pub second: Option<Event>,
    pub runner: Option<Event>,
    pub reset: Option<Event>,
    pub projection: Option<Event>,
    pub retained: Option<Event>,
    /// Isolated first neuron used for the retained forecast.
    pub isolated: Option<Unit>,
}
#[derive(Clone, Copy, Debug)]
pub struct Observation {
    pub first: Option<Event>,
    pub second: Option<Event>,
    pub loss: f64,
}

pub struct Sample {
    x: Vec<Input>,
    y: Vec<f64>,
}
impl Sample {
    pub fn new(case: &str, n: usize, seed: u64) -> Self {
        assert!(n > 0);
        let mut rng = Rng::new(10_000 + seed);
        let mut signs = Rng::new(20_000 + seed);
        let mut x = Vec::with_capacity(n);
        let mut y = Vec::with_capacity(n);
        let s = 1. / 3_f64.sqrt();
        let centers = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [s, s, s]];
        for i in 0..n {
            let mut v = [0.; 3];
            let label = match case {
                "random" | "parity" => {
                    rng.sphere(&mut v, 1.);
                    if case == "parity" {
                        (v[0] * v[1] * v[2]).signum()
                    } else if signs.uniform() < 0.5 {
                        -1.
                    } else {
                        1.
                    }
                }
                "clusters" => {
                    v = centers[i % 4].map(|u| u + 0.15 * rng.normal());
                    let norm = v.iter().map(|a| a * a).sum::<f64>().sqrt();
                    v = v.map(|a| a / norm);
                    if i % 4 == 3 { -1. } else { 1. }
                }
                _ => panic!("expected random, parity or clusters"),
            };
            x.push(v);
            y.push(label);
        }
        Self { x, y }
    }

    // For a fixed residual the field is the gradient of the homogeneous
    // potential. Its only dependence on the sample is a third moment.
    fn field(&self, r: &[f64]) -> Field {
        assert_eq!(self.x.len(), r.len());
        let mut tensor = [[[0.; 3]; 3]; 3];
        for (&x, &weight) in self.x.iter().zip(r) {
            let scale = weight / r.len() as f64;
            for i in 0..3 {
                for j in 0..3 {
                    for k in 0..3 {
                        tensor[i][j][k] += scale * x[i] * x[j] * x[k];
                    }
                }
            }
        }
        Field(tensor)
    }
    fn residual(&self, units: &[Unit], act: Activation) -> Vec<f64> {
        self.x
            .iter()
            .zip(&self.y)
            .map(|(&x, y)| y - units.iter().map(|&q| q[0] * act.eval(project(q, x)).0).sum::<f64>())
            .collect()
    }
    fn train_field(&self, units: &[Unit], act: Activation, out: &mut [Unit], cache: &mut [(f64, f64)]) -> f64 {
        out.fill([0.; 4]);
        let mut jac = 0.;
        let inv = 1. / self.x.len() as f64;
        for (&x, &y) in self.x.iter().zip(&self.y) {
            let mut r = y;
            for (&q, slot) in units.iter().zip(cache.iter_mut()) {
                let (value, slope) = act.eval(project(q, x));
                *slot = (value, q[0] * slope);
                jac += value * value + slot.1 * slot.1;
                r -= q[0] * value;
            }
            let factor = r * inv;
            for (v, &(value, d)) in out.iter_mut().zip(cache.iter()) {
                v[0] += factor * value;
                for k in 0..3 {
                    v[k + 1] += factor * d * x[k]
                }
            }
        }
        units.iter().map(squared_norm).fold(jac * inv, f64::max)
    }

    fn power(&self, q: Unit, act: Activation) -> f64 {
        let sum = self.x.iter().map(|&x| act.eval(project(q, x)).0.powi(2)).sum::<f64>();
        q[0] * q[0] * sum / self.x.len() as f64
    }

    /// Observe the first two distinct neurons whose own prediction RMS reaches
    /// the fixed threshold. A missing event is kept as None at the horizon.
    pub fn train(&self, start: &[Unit], act: Activation, scale: f64, step: f64) -> Observation {
        self.train_with_crossings(start, act, scale, step, 2, |_, _| {})
    }

    fn train_with_crossings(
        &self,
        start: &[Unit],
        act: Activation,
        scale: f64,
        step: f64,
        stop_after: usize,
        mut observe: impl FnMut(Event, &[Unit]),
    ) -> Observation {
        assert!(start.len() >= 2 && scale > 0. && step > 0.);
        assert!((1..=2).contains(&stop_after));
        let mut units: Vec<_> = start.iter().map(|q| q.map(|u| u * scale)).collect();
        let mut rk = Integrator::new(units.len());
        let mut seen = [None; 2];
        let mut count = 0;
        let mut time = 0.;
        let limit = LIMIT / scale.powi(2);
        let crossing = |state: &[Unit], skip: Option<Event>| -> Option<usize> {
            state
                .iter()
                .enumerate()
                .filter(|(i, _)| skip.is_none_or(|e| e.neuron != *i))
                .map(|(i, &q)| (i, self.power(q, act)))
                .filter(|&(_, p)| p >= THRESHOLD.powi(2))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        };
        assert!(crossing(&units, None).is_none(), "shrink the initial scale");
        for _ in 0..5_000_000 {
            let dt = rk.step(self, &units, act, step, limit - time);
            if crossing(&rk.next, seen[0]).is_some() {
                let (mut lo, mut hi) = (0., dt);
                for _ in 0..28 {
                    let mid = (lo + hi) / 2.;
                    rk.step(self, &units, act, step, mid);
                    if crossing(&rk.next, seen[0]).is_some() {
                        hi = mid
                    } else {
                        lo = mid
                    }
                }
                rk.step(self, &units, act, step, hi);
                let neuron = crossing(&rk.next, seen[0]).unwrap();
                time += hi;
                let event = Event {
                    time: time * scale.powi(2),
                    neuron,
                    q: rk.next[neuron],
                };
                observe(event, &rk.next);
                seen[count] = Some(event);
                count += 1;
            } else {
                time += dt
            }
            std::mem::swap(&mut units, &mut rk.next);
            if time >= limit || count == stop_after {
                let loss = self.residual(&units, act).iter().map(|v| v * v).sum::<f64>() / (2. * self.y.len() as f64);
                assert!(loss.is_finite());
                return Observation {
                    first: seen[0],
                    second: seen[1],
                    loss,
                };
            }
        }
        panic!("training integration exceeded step limit");
    }
    // Start a separate one-neuron fit on the predicted ray. This deliberately
    // discards components that vanish on normalization at divergence.
    fn fit(&self, q: Unit, act: Activation, step: f64) -> Vec<f64> {
        let norm = squared_norm(&q).sqrt();
        let mut u = q.map(|x| x * 0.4 / norm);
        let mut rk = Integrator::new(1);
        let mut t = 0.;
        for _ in 0..200_000 {
            t += rk.step(self, &[u], act, step, 512. - t);
            u = rk.next[0];
            if t >= 512. {
                return self.residual(&[u], act);
            }
        }
        panic!("isolated fit exceeded step limit")
    }

    // Preserve the small coordinates of the winning neuron. Allow time for
    // O(1/scale) motion after its own first crossing, still o(1/scale²).
    fn retained_fit(&self, initial: Unit, act: Activation, scale: f64, step: f64) -> Option<Unit> {
        let mut u = initial.map(|x| x * scale);
        let mut rk = Integrator::new(1);
        let mut t = 0.;
        let mut end = LIMIT / scale.powi(2);
        let mut crossed = false;
        for _ in 0..5_000_000 {
            t += rk.step(self, &[u], act, step, end - t);
            u = rk.next[0];
            if !crossed && self.power(u, act) >= THRESHOLD.powi(2) {
                end = t + scale.powf(-1.5);
                crossed = true;
            }
            if t >= end {
                return crossed.then_some(u);
            }
        }
        panic!("retained fit exceeded step limit")
    }
    fn forecast(&self, start: &[Unit], act: Activation, scale: f64, step: f64, radius: f64) -> Prediction {
        let all: Vec<_> = start.iter().copied().enumerate().collect();
        let field = self.field(&self.y);
        let first = field.race(&all, 0., step, radius);
        let mut out = Prediction {
            first,
            second: None,
            runner: None,
            reset: None,
            projection: None,
            retained: None,
            isolated: None,
        };
        let Some(w) = first else { return out };
        let mut original = Vec::new();
        let mut live = Vec::new();
        for &(i, q) in &all {
            if i == w.neuron {
                continue;
            }
            let (v, at) = field.until(q, 0., w.time, step, radius);
            assert!(at >= w.time && squared_norm(&v) < radius * radius, "unresolved tie");
            live.push((i, v));
            original.push((i, q));
        }
        let r = self.fit(w.q, act, step * 10.);
        let next = self.field(&r);
        if let Some(solo) = self.retained_fit(start[w.neuron], act, scale, step * 10.) {
            out.isolated = Some(solo);
            out.retained = self.field(&self.residual(&[solo], act)).race(&live, w.time, step, radius);
        }
        out.second = next.race(&live, w.time, step, radius);
        out.runner = field.race(&live, w.time, step, radius);
        out.reset = next.race(&original, w.time, step, radius);
        let c: Vec<_> = self.x.iter().map(|&x| project(w.q, x).powi(3)).collect();
        let b = c.iter().zip(&self.y).map(|(v, y)| v * y).sum::<f64>() / c.iter().map(|v| v * v).sum::<f64>();
        let projected: Vec<_> = c.iter().zip(&self.y).map(|(v, y)| y - b * v).collect();
        out.projection = self.field(&projected).race(&live, w.time, step, radius);
        out
    }
    pub fn predict(&self, start: &[Unit], act: Activation, scale: f64, fine: bool) -> Prediction {
        if fine {
            self.forecast(start, act, scale, 0.02, 2048.)
        } else {
            self.forecast(start, act, scale, 0.04, 1024.)
        }
    }
}

struct Field([[[f64; 3]; 3]; 3]);
impl Field {
    fn velocity(&self, q: Unit) -> Unit {
        let mut v = [0.; 4];
        for i in 0..3 {
            let mut a = 0.;
            for j in 0..3 {
                for k in 0..3 {
                    a += self.0[i][j][k] * q[j + 1] * q[k + 1]
                }
            }
            v[0] += q[i + 1] * a;
            v[i + 1] = 3. * q[0] * a;
        }
        v
    }
    fn until(&self, mut q: Unit, mut t: f64, end: f64, step: f64, radius: f64) -> (Unit, f64) {
        while t < end && squared_norm(&q) < radius * radius {
            let dt = (step / squared_norm(&q)).min(end - t);
            assert!(t + dt > t);
            let a = self.velocity(q);
            let b = self.velocity(add(q, a, dt / 2.));
            let c = self.velocity(add(q, b, dt / 2.));
            let d = self.velocity(add(q, c, dt));
            for i in 0..4 {
                q[i] += dt * (a[i] + 2. * b[i] + 2. * c[i] + d[i]) / 6.;
            }
            t += dt;
        }
        (q, t)
    }
    fn race(&self, live: &[(usize, Unit)], begin: f64, step: f64, radius: f64) -> Option<Event> {
        let mut winner = None;
        let mut end = LIMIT;
        for &(neuron, q) in live {
            let (q, time) = self.until(q, begin, end, step, radius);
            if time < end && squared_norm(&q) >= radius * radius {
                winner = Some(Event { time, neuron, q });
                end = time;
            }
        }
        winner
    }
}

struct Integrator {
    next: Vec<Unit>,
    work: Vec<Unit>,
    velocity: Vec<Unit>,
    cache: Vec<(f64, f64)>,
}
impl Integrator {
    fn new(n: usize) -> Self {
        Self {
            next: vec![[0.; 4]; n],
            work: vec![[0.; 4]; n],
            velocity: vec![[0.; 4]; n],
            cache: vec![(0., 0.); n],
        }
    }
    fn step(&mut self, data: &Sample, start: &[Unit], act: Activation, step: f64, cap: f64) -> f64 {
        self.next.copy_from_slice(start);
        self.work.copy_from_slice(start);
        let mut dt = cap;
        for (stage, (h, k)) in [(0.5, 1.), (0.5, 2.), (1., 2.), (0., 1.)].into_iter().enumerate() {
            let rate = data.train_field(&self.work, act, &mut self.velocity, &mut self.cache);
            if stage == 0 {
                dt = dt.min(step / rate);
                assert!(dt > 0. && dt.is_finite())
            }
            for (i, &q) in start.iter().enumerate() {
                self.next[i] = add(self.next[i], self.velocity[i], k * dt / 6.);
                self.work[i] = add(q, self.velocity[i], h * dt);
            }
        }
        dt
    }
}

pub fn start(seed: u64) -> Vec<Unit> {
    gaussian(seed, WIDTH)
}

/// Signed cosine of two individual prediction vectors on independent probes.
/// The forecast uses the cubic profile even when the full model uses tanh.
pub fn similarity(predicted: Event, observed: Event, act: Activation, seed: u64) -> f64 {
    let mut dot = 0.;
    let mut p = 0.;
    let mut o = 0.;
    let mut rng = Rng::new(30_000 + seed);
    for _ in 0..256 {
        let mut x = [0.; 3];
        rng.sphere(&mut x, 1.);
        let a = predicted.q[0] * project(predicted.q, x).powi(3);
        let b = observed.q[0] * act.eval(project(observed.q, x)).0;
        dot += a * b;
        p += a * a;
        o += b * b;
    }
    dot / (p * o).sqrt()
}

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-finite-samples",
    title: "Which two neurons grow first on random, clustered and parity samples?",
    file: file!(),
    method: "Draw eight independent standard Gaussian four-vectors per seed, output first. For seeds 737–740 use 16 examples each on the unit sphere in three dimensions. Draw normalized Gaussians with seed 10000 + seed. Use either independent signs (negative below 0.5, uniform stream seeded with 20000 + seed) or the sign of the coordinate product. For clusters restart the input stream, cycle through the three positive axes then the normalized all-ones vector, add independent Gaussian noise of standard deviation 0.15, renormalize and use labels 1,1,1,−1. For each sample train both layers without bias from scale 0.04 on half mean squared error with summed outputs, once with z³ and once with z² tanh(z). Measure the first two distinct neurons reaching individual root mean square prediction 0.05 by scaled time 6, bisecting for 28 iterations. Integrate by RK4 in physical time with step 0.6 divided by the greater of maximum squared neuron norm and mean squared norm of the network prediction gradient. Forecast on the squared-scale clock by RK4 from unscaled starts in the gradient of output weight times mean residual-weighted cubed projection. Start with labels as residual, step 0.04 divided by squared neuron norm, taking first reach of norm 1024 as divergence. Keep surviving states. Switch to the residual of the first neuron fitted alone from norm 0.4 along its predicted direction for 512 physical time units with step factor 0.4. Compare keeping labels, resetting survivors to their starts, removing only the projection onto the winner's cubed projections, and fitting alone from the actual scaled start until 125 physical time units after the first accepted step reaching 0.05. Score both identities in order, RMS relative error in absolute second time and mean signed second prediction cosine using 256 fresh unit sphere probes (seed 30000 + seed, cubic profile for forecast). Separately compare the two fits on random signs with eight examples, seed 728, both activations.",
    run,
};

fn run() -> Vec<Finding> {
    let mut hits = [0; 5];
    let mut time_error = 0.;
    let mut cosine = 0.;
    for seed in 737..=740 {
        let units = start(seed);
        for case in ["random", "clusters", "parity"] {
            let sample = Sample::new(case, 16, seed);
            for act in [Activation::Tanh, Activation::Cubic] {
                let p = sample.predict(&units, act, 0.04, false);
                let o = sample.train(&units, act, 0.04, 0.6);
                let first = o.first.unwrap();
                let second = o.second.unwrap();
                for (hit, event) in hits.iter_mut().zip([p.second, p.runner, p.reset, p.projection, p.retained]) {
                    *hit += usize::from(first.neuron == p.first.unwrap().neuron && event.is_some_and(|e| e.neuron == second.neuron));
                }
                time_error += (p.second.unwrap().time / second.time - 1.).powi(2);
                cosine += similarity(p.second.unwrap(), second, act, seed);
            }
        }
    }
    let mut repaired = 0;
    let mut best_ray = -1_f64;
    let mut worst_retained = 1_f64;
    let sample = Sample::new("random", 8, 728);
    for act in [Activation::Tanh, Activation::Cubic] {
        let units = start(728);
        let p = sample.predict(&units, act, 0.04, false);
        let o = sample.train(&units, act, 0.04, 0.6);
        let second = o.second.unwrap();
        let ray = p.second.unwrap();
        let retained = p.retained.unwrap();
        repaired += usize::from(
            p.first.unwrap().neuron == o.first.unwrap().neuron && ray.neuron != second.neuron && retained.neuron == second.neuron,
        );
        best_ray = best_ray.max(similarity(ray, second, act, 728));
        worst_retained = worst_retained.min(similarity(retained, second, act, 728));
    }
    let finding = |name: &str, value, expected| Finding {
        name: name.into(),
        value,
        expected,
    };
    let exact = |value| Expected::Near { value, within: 0. };
    let mut out = Vec::new();
    for ((name, value), expected) in [
        "Fit from direction",
        "Original runner-up",
        "Reset survivors",
        "Projection only",
        "Fit from original weights",
    ]
    .into_iter()
    .zip(hits)
    .zip([24., 16., 18., 22., 23.])
    {
        out.push(finding(
            &format!("{name}, both identities correct out of 24"),
            value as f64,
            exact(expected),
        ));
    }
    out.extend([
        finding(
            "Direction fit, RMS relative second time error",
            (time_error / 24.).sqrt(),
            Expected::AtMost(0.01),
        ),
        finding("Direction fit, mean second cosine", cosine / 24., Expected::AtLeast(0.99)),
        finding("Seed 728, missed second choices recovered", repaired as f64, exact(2.)),
        finding("Seed 728, higher second cosine from direction", best_ray, Expected::AtMost(-0.30)),
        finding(
            "Seed 728, lower second cosine from original weights",
            worst_retained,
            Expected::AtLeast(0.99),
        ),
    ]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_positive_projection_grows_on_the_inverse_scale_clock() {
        let sample = Sample {
            x: vec![[1., 0., 0.], [0., 1., 0.]],
            y: vec![1., 1.],
        };
        for act in [Activation::Tanh, Activation::Cubic] {
            // Numerically solve a² = integral of 2 phi/phi' and a phi(u)=1.
            let output = |u: f64| {
                let step = u / 1024.;
                let j = (0..1024)
                    .map(|i| {
                        let (value, slope) = act.eval((i as f64 + 0.5) * step);
                        2. * value / slope * step
                    })
                    .sum::<f64>();
                j.sqrt()
            };
            let (mut lo, mut hi) = (0., 3.);
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if output(mid) * act.eval(mid).0 < 1. { lo = mid } else { hi = mid }
            }
            // The unscaled first vector (1,1,1/2) has reciprocal gap one.
            let expected = 2. / (3. * output(hi));
            for eps in [0.04, 0.02, 0.01, 0.005] {
                let mut units = vec![[eps, eps, 0.5 * eps, 0.], [0.2 * eps, 0., 0.2 * eps * 3_f64.sqrt(), 0.]];
                let mut rk = Integrator::new(2);
                let mut t = 0.;
                let mut first = None;
                let mut measured = None;
                for _ in 0..100_000 {
                    t += rk.step(&sample, &units, act, 0.25, f64::INFINITY);
                    std::mem::swap(&mut units, &mut rk.next);
                    let r = sample.residual(&units, act);
                    if first.is_none() && r[0] <= 0.5 {
                        first = Some(t)
                    }
                    if r[1] <= 0.5 {
                        measured = Some(eps * (t - first.unwrap()));
                        break;
                    }
                }
                let observed = measured.unwrap();
                println!("{act:?},{eps},{observed},{expected}");
                if eps == 0.005 {
                    assert!((observed / expected - 1.).abs() < 0.01)
                }
            }
        }
    }

    #[test]
    fn moment_tensor_matches_direct_gradient() {
        let sample = Sample::new("clusters", 16, 705);
        let q = start(701)[0];
        let r = sample.residual(&start(708), Activation::Cubic);
        let v = sample.field(&r).velocity(q);
        let objective = |q: Unit| q[0] * sample.x.iter().zip(&r).map(|(&x, r)| r * project(q, x).powi(3)).sum::<f64>() / r.len() as f64;
        for i in 0..4 {
            let mut delta = [0.; 4];
            delta[i] = 1e-5;
            let estimate = (objective(add(q, delta, 1.)) - objective(add(q, delta, -1.))) / 2e-5;
            assert!((estimate - v[i]).abs() < 1e-7);
        }
    }

    #[test]
    fn training_field_is_negative_loss_gradient() {
        let sample = Sample::new("parity", 11, 702);
        for act in [Activation::Cubic, Activation::Tanh] {
            let units = start(705);
            let mut out = vec![[0.; 4]; WIDTH];
            sample.train_field(&units, act, &mut out, &mut [(0., 0.); WIDTH]);
            for j in 0..WIDTH {
                for k in 0..4 {
                    let loss = |h: f64| {
                        let mut q = units.clone();
                        q[j][k] += h;
                        sample.residual(&q, act).iter().map(|r| r * r).sum::<f64>() / 22.
                    };
                    let g = (loss(1e-5) - loss(-1e-5)) / 2e-5;
                    assert!((g + out[j][k]).abs() < 1e-6);
                }
            }
        }
    }

    #[test]
    fn orthogonal_inputs_distinguish_a_small_coordinate_from_zero() {
        let data = Sample {
            x: vec![[1., 0., 0.], [0., 1., 0.]],
            y: vec![1., 1.],
        };
        for act in [Activation::Cubic, Activation::Tanh] {
            for p in [0., 0.5] {
                let start = [[1., 1., p, 0.], [0.2, 0., 0.2 * 3_f64.sqrt(), 0.]];
                let o = data.train(&start, act, 0.02, 0.6);
                let forecast = data.predict(&start, act, 0.02, false);
                assert_eq!(o.first.unwrap().neuron, 0);
                assert_eq!(forecast.second.unwrap().neuron, 1);
                assert_eq!(forecast.retained.is_some(), p == 0.);
                assert_eq!(o.second.is_some(), p == 0.);
                if p > 0. {
                    assert!(o.loss < 1e-12)
                }
            }
        }
    }

    #[test]
    fn one_axis_has_a_closed_form_growth_time() {
        let data = Sample {
            x: vec![[1., 0., 0.], [0., 1., 0.]],
            y: vec![1., 1.],
        };
        let q = [1., 3_f64.sqrt(), 0., 0.];
        let (_, time) = data.field(&data.y).until(q, 0., LIMIT, 0.02, 2048.);
        assert!((time - 1. / (3. * 3_f64.sqrt())).abs() < 1e-6);
    }
}
