//! Forecast a second loss drop from initialization, then test that forecast
//! against an independent integration with all units and all residuals live.
use super::{Unit, adam, gaussian, growth_time, outputs, predicted_direction, predictions, products, squared_norm, velocity};
use crate::{Expected, Experiment, Finding};

pub mod recursive;

pub const PLATEAU: f64 = 49. / 122.;
pub const FIRST: f64 = 0.45;
pub const SECOND: f64 = PLATEAU - 0.01;
pub const FLOW_STEP: f64 = 0.30;
const HORIZON: f64 = 4.;
const RADIUS: f64 = 1024.;

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub time: f64,
    pub neuron: usize,
    pub vertex: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Forecast {
    pub first: Event,
    pub runner_up: Event,
    pub second: Event,
}

/// Use a different predictor on each side of the first growth time.
/// The initial weights are in units of the initialization scale.
pub fn forecast(start: &[Unit]) -> Forecast {
    predict_with_step(start, 0.04)
}

fn predict_with_step(start: &[Unit], step: f64) -> Forecast {
    assert!(start.len() >= 2 && step > 0.);
    let mut order: Vec<_> = start
        .iter()
        .enumerate()
        .map(|(neuron, &q)| Event {
            time: growth_time(q),
            neuron,
            vertex: predicted_direction(q) % 4,
        })
        .collect();
    order.sort_by(|a, b| a.time.total_cmp(&b.time));
    let first = order[0];
    assert!(first.time < order[1].time);
    let mut residual = [63. / 61.; 4];
    residual[first.vertex] = 7. / 61.;
    let mut second = None;
    for event in &order[1..] {
        let neuron = event.neuron;
        let mut q = start[neuron];
        let mut tau = 0.;
        while tau < first.time {
            let dt = (step / squared_norm(&q)).min(first.time - tau);
            q = advance(q, [1.; 4], dt);
            tau += dt;
        }
        // A candidate that has not reached the cutoff by the current best
        // time cannot have an earlier radius crossing.
        let cutoff = second.map_or(HORIZON, |e: Event| e.time);
        while tau < cutoff && squared_norm(&q) < RADIUS * RADIUS {
            let ds = (step / squared_norm(&q)).min(cutoff - tau);
            q = advance(q, residual, ds);
            tau += ds;
        }
        if squared_norm(&q) >= RADIUS * RADIUS && tau < cutoff {
            second = Some(Event {
                time: tau,
                neuron,
                vertex: peak(q),
            });
        }
    }
    Forecast {
        first,
        runner_up: order[1],
        second: second.expect("no second growth before the forecast horizon"),
    }
}

/// Gradient of the residual-weighted quartic potential in scaled variables.
fn cubic(q: Unit, residual: Unit) -> Unit {
    let z = products(q);
    let da = (0..4).map(|i| residual[i] * z[i].powi(3)).sum::<f64>() / 4.;
    let [a, b, c, d] = std::array::from_fn(|i| 3. * q[0] * residual[i] * z[i] * z[i] / (4. * 3f64.sqrt()));
    [da, a + b - c - d, a - b + c - d, a - b - c + d]
}

fn add(q: Unit, v: Unit, h: f64) -> Unit {
    std::array::from_fn(|i| q[i] + h * v[i])
}

fn advance(q: Unit, residual: Unit, dt: f64) -> Unit {
    let k1 = cubic(q, residual);
    let k2 = cubic(add(q, k1, 0.5 * dt), residual);
    let k3 = cubic(add(q, k2, 0.5 * dt), residual);
    let k4 = cubic(add(q, k3, dt), residual);
    std::array::from_fn(|i| q[i] + dt / 6. * (k1[i] + 2. * k2[i] + 2. * k3[i] + k4[i]))
}

// Largest signed prediction. The activation is odd and increasing.
fn peak(unit: Unit) -> usize {
    let z = products(unit).map(|x| unit[0] * x);
    (0..4).max_by(|&i, &j| z[i].total_cmp(&z[j])).unwrap()
}

fn loss(units: &[Unit]) -> f64 {
    squared_norm(&outputs(units).map(|x| 1. - x)) / 8.
}

fn dominant(units: &[Unit], skip: Option<usize>, time: f64) -> Event {
    let (neuron, _) = units
        .iter()
        .enumerate()
        .filter(|(i, _)| Some(*i) != skip)
        .map(|(i, &u)| (i, squared_norm(&predictions(u))))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    Event {
        time,
        neuron,
        vertex: peak(units[neuron]),
    }
}

fn rate(units: &[Unit]) -> f64 {
    let mut bound = 0.0_f64;
    let mut slope = 0.;
    for &u in units {
        let r = u[1..].iter().map(|x| x * x).sum::<f64>().sqrt();
        bound = bound.max(r * r).max(u[0].abs() * r);
        slope += adam::activation(r).powi(2) + (u[0] * adam::derivative(r)).powi(2);
    }
    bound.max(slope / 4.)
}

/// A forecast never enters the full solver or its stopping rule.
pub fn train(start: &[Unit], scale: f64, step: f64) -> (Event, Event) {
    train_with_trace(start, scale, step, |_, _| {})
}

/// Report scaled time and loss after each accepted step through the second crossing.
pub fn train_with_trace(start: &[Unit], scale: f64, step: f64, mut observe: impl FnMut(f64, f64)) -> (Event, Event) {
    assert!(start.len() >= 2 && scale > 0. && step > 0.);
    let mut units: Vec<_> = start.iter().map(|q| q.map(|x| x * scale)).collect();
    assert!(loss(&units) > FIRST);
    observe(0., loss(&units));
    let mut solver = Integrator::new(units.len());
    let mut t = 0.;
    let mut first: Option<Event> = None;
    for _ in 0..20_000_000 {
        let dt = step / rate(&units);
        let next = solver.step(&units, dt);
        let target = if first.is_none() { FIRST } else { SECOND };
        let next_loss = loss(next);
        if next_loss <= target {
            let (mut lo, mut hi) = (0., dt);
            for _ in 0..28 {
                let mid = (lo + hi) / 2.;
                if loss(solver.step(&units, mid)) <= target {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            let at = solver.step(&units, hi);
            let time = (t + hi) * scale * scale;
            observe(time, loss(at));
            if let Some(leader) = first {
                return (leader, dominant(at, Some(leader.neuron), time));
            }
            first = Some(dominant(at, None, time));
            units.copy_from_slice(at);
            t += hi;
        } else {
            units.copy_from_slice(next);
            t += dt;
            observe(t * scale * scale, next_loss);
        }
        assert!(
            t * scale * scale < HORIZON,
            "no second loss crossing before the integration horizon"
        );
    }
    panic!("integration step limit reached")
}

/// Classical fourth-order Runge–Kutta with fresh predictions at each stage.
struct Integrator {
    stage: Vec<Unit>,
    next: Vec<Unit>,
}
impl Integrator {
    fn new(width: usize) -> Self {
        Self {
            stage: vec![[0.; 4]; width],
            next: vec![[0.; 4]; width],
        }
    }
    fn step(&mut self, start: &[Unit], dt: f64) -> &[Unit] {
        self.stage.copy_from_slice(start);
        self.next.copy_from_slice(start);
        for (h, weight) in [(0.5, 1.), (0.5, 2.), (1., 2.), (0., 1.)] {
            let residual = outputs(&self.stage).map(|x| x - 1.);
            for ((q, x), sum) in start.iter().zip(&mut self.stage).zip(&mut self.next) {
                let v = velocity(*x, residual);
                *sum = add(*sum, v, weight * dt / 6.);
                *x = add(*q, v, h * dt);
            }
        }
        &self.next
    }
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-second-feature",
    title: "Which neuron grows second on the tetrahedron?",
    file: file!(),
    method: "Four tetrahedral unit inputs, labels one, no biases, output scale one, activation z² tanh z. Train both layers on half \
        the mean squared error. Use independent standard normal starts from seeds 201–232 at width 8 and 301–364 at width 12, \
        multiplied in turn by 0.03, 0.10 and 0.15 for training. Rank the unscaled units by the growth integral (eight-point \
        Gauss–Legendre on successive panels of ratio 1.5 after removing the smallest square root, through 10⁸ times the \
        largest entry in magnitude). Compare the original runner-up with a second forecast. Evolve every survivor by the \
        gradient of the mean residual-weighted cubic response times the output weight, with residuals one until the first \
        growth time and then 7/61 on its predicted vertex and 63/61 elsewhere. Take the first norm reaching 1024 with RK4 \
        steps 0.04 divided by squared norm, clipped at the switch. Independently integrate the coupled flow by RK4 with step \
        0.30 divided by the maximum of input norm squared, absolute output weight times input norm and one quarter the sum \
        over units of squared activation plus squared output-weighted derivative at the input norm. Bisect each loss crossing \
        28 times. At 0.45 and 49/122 − 0.01 choose the unit with largest prediction norm, excluding the observed first at the \
        second crossing. Score the neuron and the vertex of its largest signed prediction jointly. At scale 0.03 compare \
        absolute relative timing errors against the second crossing on the clock scaled by the squared initialization scale. \
        Repeat with half the flow step and use the finer crossing as the denominator for the step \
        comparison.",
    run,
};

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    for (scale, expected) in [(0.03, [96, 75, 96]), (0.10, [95, 79, 90]), (0.15, [95, 82, 84])] {
        measure_scale(scale, expected, &mut findings);
    }
    findings
}

fn measure_scale(scale: f64, expected: [usize; 3], findings: &mut Vec<Finding>) {
    let mut first_hits = 0;
    let mut original_hits = 0;
    let mut residual_hits = 0;
    let mut same_vertex = 0;
    let mut changes = 0;
    let mut old_error = 0_f64;
    let mut new_error = 0_f64;
    let mut step_error = 0_f64;
    let matches = |x: Event, y: Event| x.neuron == y.neuron && x.vertex == y.vertex;
    for (width, seeds) in [(8, 201..=232), (12, 301..=364)] {
        for seed in seeds {
            let start = gaussian(seed, width);
            let p = forecast(&start);
            let (first, second) = train(&start, scale, FLOW_STEP);
            let (fine_first, fine_second) = train(&start, scale, FLOW_STEP / 2.);
            first_hits += usize::from(matches(first, p.first));
            original_hits += usize::from(matches(second, p.runner_up));
            residual_hits += usize::from(matches(second, p.second));
            same_vertex += usize::from(p.runner_up.vertex == p.first.vertex);
            changes += usize::from(!matches(first, fine_first) || !matches(second, fine_second));
            old_error = old_error.max((p.runner_up.time / second.time - 1.).abs());
            new_error = new_error.max((p.second.time / second.time - 1.).abs());
            step_error = step_error.max((second.time / fine_second.time - 1.).abs());
        }
    }
    let count = |name: &str, value: usize, expected: usize| Finding {
        name: format!("{name} at scale {scale:.2}"),
        value: value as f64,
        expected: Expected::Near {
            value: expected as f64,
            within: 0.,
        },
    };
    findings.extend([
        count("Correct first neuron and vertex", first_hits, expected[0]),
        count("Correct second neuron and vertex from original order", original_hits, expected[1]),
        count("Correct second neuron and vertex after residual update", residual_hits, expected[2]),
        count("Starts with a changed choice at half step", changes, 0),
        Finding {
            name: format!("Maximum relative shift in second crossing at half step at scale {scale:.2}"),
            value: step_error,
            expected: Expected::AtMost(0.0001),
        },
    ]);
    if scale == 0.03 {
        findings.extend([
            count("Original runner-up on the first vertex", same_vertex, 20),
            Finding {
                name: "Maximum relative error in original second time at scale 0.03".into(),
                value: old_error,
                expected: Expected::AtLeast(0.78),
            },
            Finding {
                name: "Maximum relative error in updated second time at scale 0.03".into(),
                value: new_error,
                expected: Expected::AtMost(0.009),
            },
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_the_switch_the_vector_field_is_the_product_equation() {
        let q = [-0.3, 0.7, 1.1, -1.3];
        for (i, actual) in cubic(q, [1.; 4]).iter().enumerate() {
            let expected = q.iter().product::<f64>() / q[i] * 2. / 3_f64.sqrt();
            assert!((actual - expected).abs() < 1e-14);
        }
    }

    #[test]
    fn full_step_agrees_with_extrapolated_midpoint() {
        let q = gaussian(129, 4);
        let dt = 0.002 / rate(&q);
        let mut solver = Integrator::new(q.len());
        let mut reference = super::super::Solver::new(q.len());
        for (x, y) in solver.step(&q, dt).iter().flatten().zip(reference.step(&q, dt).iter().flatten()) {
            assert!((x - y).abs() < 1e-12);
        }
    }

    #[test]
    fn forecast_is_stable_to_halving_its_own_step() {
        for (width, seeds) in [(8, 201..=232), (12, 301..=364)] {
            for seed in seeds {
                let q = gaussian(seed, width);
                let x = forecast(&q).second;
                let y = predict_with_step(&q, 0.02).second;
                assert_eq!((x.neuron, x.vertex), (y.neuron, y.vertex));
                assert!((x.time / y.time - 1.).abs() < 1e-5);
            }
        }
    }
}
