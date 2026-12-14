//! Switch the leading equation after every arrival, retaining every surviving
//! neuron's state. The network integration never reads the forecast.
use super::{
    Event, FIRST, Integrator, RADIUS, SECOND, Unit, advance, growth_time, loss, peak, predicted_direction, predictions, products, rate,
    squared_norm,
};

pub const HORIZON: f64 = 12.;
pub const TARGETS: [f64; 4] = [FIRST, SECOND, 0.24, 0.115];
pub type Sequence = [Option<Event>; 4];

/// Time left when the residual is supported on just one vertex.
/// p² − 3a² is constant, with p the projection on that vertex.
fn last_delay(q: Unit, vertex: usize) -> f64 {
    let p = products(q)[vertex];
    let speed = p.abs() + 3_f64.sqrt() * q[0] * p.signum();
    if p == 0. || speed <= 0. {
        return f64::INFINITY;
    }
    4. / (3_f64.sqrt() * p.abs() * speed)
}

fn advance_until(mut q: Unit, residual: Unit, mut time: f64, end: f64, step: f64) -> (Unit, f64) {
    while time < end && squared_norm(&q) < RADIUS * RADIUS {
        let dt = (step / squared_norm(&q)).min(end - time);
        assert!(dt > 0. && time + dt > time);
        q = advance(q, residual, dt);
        time += dt;
    }
    (q, time)
}

pub fn forecast(start: &[Unit]) -> Sequence {
    predict(start, 0.04)
}

fn predict(start: &[Unit], step: f64) -> Sequence {
    assert!(start.len() >= 4);
    let mut events = [None; 4];
    let mut live: Vec<_> = start.iter().copied().enumerate().collect();
    let mut remaining = [true; 4];
    let mut residual = [1.; 4];
    let mut time = 0.;
    for (stage, slot) in events.iter_mut().enumerate() {
        let mut best = None;
        let mut end = HORIZON;
        for &(neuron, q) in &live {
            let (arrival, vertex) = match stage {
                0 => (growth_time(q), predicted_direction(q) % 4),
                3 => {
                    let vertex = remaining.iter().position(|&x| x).unwrap();
                    (time + last_delay(q, vertex), vertex)
                }
                _ => {
                    let (at, t) = advance_until(q, residual, time, end, step);
                    if squared_norm(&at) < RADIUS * RADIUS {
                        continue;
                    }
                    (t, peak(at))
                }
            };
            if arrival < end {
                best = Some(Event {
                    time: arrival,
                    neuron,
                    vertex,
                });
                end = arrival;
            }
        }
        let Some(event) = best else { break };
        assert!(remaining[event.vertex] && time < end, "ambiguous growth at the numerical cutoff");
        *slot = Some(event);
        if stage == 3 {
            break;
        }
        remaining[event.vertex] = false;
        live.retain(|&(j, _)| j != event.neuron);
        for (_, q) in &mut live {
            let (next, t) = advance_until(*q, residual, time, end, step);
            assert!(t >= end && squared_norm(&next) < RADIUS * RADIUS, "unresolved tie");
            *q = next;
        }
        time = end;
        residual = if stage == 0 {
            remaining.map(|open| if open { 63. / 61. } else { 7. / 61. })
        } else {
            remaining.map(|open| f64::from(u8::from(open)))
        };
    }
    events
}

/// The measured order excludes units already observed at earlier crossings.
/// Vertices are never masked in the measurement.
pub fn train(start: &[Unit], scale: f64, step: f64) -> Sequence {
    integrate(start, scale, step, false, |_, _| {})
}

/// Continue the loss trace after the fourth crossing down to 0.001 or the time limit.
pub fn trajectory(start: &[Unit], scale: f64, step: f64, trace: impl FnMut(f64, f64)) -> Sequence {
    integrate(start, scale, step, true, trace)
}

fn integrate(start: &[Unit], scale: f64, step: f64, tail: bool, mut trace: impl FnMut(f64, f64)) -> Sequence {
    assert!(start.len() >= 4 && scale > 0. && step > 0.);
    let mut units: Vec<_> = start.iter().map(|q| q.map(|x| x * scale)).collect();
    let mut selected = vec![false; units.len()];
    let mut solver = Integrator::new(units.len());
    let mut events = [None; 4];
    let mut stage = 0;
    let mut t = 0.;
    let end = HORIZON / scale.powi(2);
    assert!(loss(&units) > FIRST);
    trace(0., loss(&units));
    for _ in 0..20_000_000 {
        let dt = (step / rate(&units)).min(end - t);
        let next = solver.step(&units, dt);
        let value = loss(next);
        assert!(value.is_finite());
        let target = TARGETS.get(stage).copied().unwrap_or(0.001);
        if value <= target {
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
            units.copy_from_slice(at);
            t += hi;
            let time = t * scale.powi(2);
            trace(time, loss(&units));
            if stage == 4 {
                return events;
            }
            let (neuron, _) = units
                .iter()
                .enumerate()
                .filter(|(i, _)| !selected[*i])
                .map(|(i, &q)| (i, squared_norm(&predictions(q))))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            selected[neuron] = true;
            events[stage] = Some(Event {
                time,
                neuron,
                vertex: peak(units[neuron]),
            });
            stage += 1;
        } else {
            units.copy_from_slice(next);
            t += dt;
            trace(t * scale.powi(2), value);
        }
        if (stage == 4 && !tail) || t >= end {
            return events;
        }
    }
    panic!("training exceeded the step budget")
}

pub static EXPERIMENT: crate::Experiment = crate::Experiment {
    id: "neuron-recursive-growth",
    title: "Four successive loss crossings on the tetrahedron",
    file: file!(),
    method: "Use 12 neurons with independent standard normal weights from seeds 401–408, output weight first. \
        On the four unit tetrahedral inputs with labels one, activation z² tanh z, no biases and output scale one, \
        forecast from the unscaled starts by the first growth integral, then retain every survivor's state at each switch. \
        Use unit residuals first, then 7/61 on the first peak and 63/61 elsewhere, then zero on covered vertices and one elsewhere. \
        Integrate the rescaled quartic gradients by RK4 with step 0.04 divided by squared norm to a norm of 1024 for the second \
        and third arrivals. Use the single-vertex formula for the fourth. Independently train both layers at scale 0.05 \
        by gradient flow on half the mean squared error. Use RK4 with step 0.60 divided by the maximum of input norm squared, \
        absolute output weight times input norm and one quarter the sum of squared activations plus squared output-weighted \
        derivatives at input norms. Repeat with 0.30. Bisect loss crossings at 0.45, 49/122 − 0.01, 0.24 and 0.115 \
        28 times. Exclude all earlier observed neurons and take the largest prediction norm and its largest signed \
        prediction's vertex. Stop both calculations at scaled time 12. Count matched neuron and vertex pairs per stage, \
        reporting missing events separately. Divide absolute time errors by measured times and step differences by finer times.",
    run,
};

fn key(e: Option<Event>) -> Option<(usize, usize)> {
    e.map(|event| (event.neuron, event.vertex))
}

fn run() -> Vec<crate::Finding> {
    use crate::{Expected, Finding};
    let mut hits = [0; 4];
    let mut paired = [0; 4];
    let mut changed = 0;
    let mut timing = 0_f64;
    let mut refinement = 0_f64;
    for seed in 401..=408 {
        let start = super::gaussian(seed, 12);
        let prediction = forecast(&start);
        let coarse = train(&start, 0.05, 0.60);
        let fine = train(&start, 0.05, 0.30);
        for i in 0..4 {
            let (p, x, y) = (prediction[i], coarse[i], fine[i]);
            changed += usize::from(key(x) != key(y));
            paired[i] += usize::from(p.is_some() && x.is_some());
            if let (Some(p), Some(x)) = (p, x) {
                hits[i] += usize::from((p.neuron, p.vertex) == (x.neuron, x.vertex));
                if i >= 2 {
                    timing = timing.max((p.time / x.time - 1.).abs());
                }
            }
            if let (Some(x), Some(y)) = (x, y) {
                refinement = refinement.max((x.time / y.time - 1.).abs());
            }
        }
    }
    let count = |name: String, value: usize, expected: usize| Finding {
        name,
        value: value as f64,
        expected: Expected::Near {
            value: expected as f64,
            within: 0.,
        },
    };
    let mut findings = vec![];
    for (i, required) in [8, 8, 8, 7].into_iter().enumerate() {
        findings.push(count(
            format!("Correct observed neuron and vertex at crossing {}", i + 1),
            hits[i],
            required,
        ));
    }
    findings.push(count("Fourth events present in both calculations by time 12".into(), paired[3], 8));
    findings.push(count("Choices or crossing statuses changed by halving the step".into(), changed, 0));
    findings.push(Finding {
        name: "Maximum absolute relative time error at paired third and fourth crossings".into(),
        value: timing,
        expected: Expected::AtMost(0.015),
    });
    findings.push(Finding {
        name: "Maximum relative time shift across all crossings at half step".into(),
        value: refinement,
        expected: Expected::AtMost(0.0015),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_vertex_includes_a_non_escaping_region() {
        let q = [-2., 1., 0., 0.];
        assert_eq!(last_delay(q, 0), f64::INFINITY);
        assert_eq!(last_delay([2., 0., 0., 0.], 1), f64::INFINITY);
        let mut q = [-0.2, 1.1, 0.3, -0.2];
        let before = last_delay(q, 0);
        assert!(before.is_finite());
        for _ in 0..100 {
            q = advance(q, [1., 0., 0., 0.], 0.001);
        }
        assert!((last_delay(q, 0) + 0.1 - before).abs() < 1e-11);
        assert_eq!(last_delay(q, 0), last_delay(q.map(|x| -x), 0));
    }

    #[test]
    fn tracing_preserves_the_four_observations() {
        let start = super::super::gaussian(402, 12);
        let expected = train(&start, 0.08, 0.6);
        let mut last = (0., 1.);
        let actual = trajectory(&start, 0.08, 0.6, |time, value| {
            assert!(time >= last.0);
            last = (time, value);
        });
        assert!(last.1 <= 0.001 && last.0 > expected[3].unwrap().time);
        for (x, y) in expected.into_iter().zip(actual) {
            assert_eq!(key(x), key(y));
            assert_eq!(x.unwrap().time, y.unwrap().time);
        }
    }

    #[test]
    fn earlier_forecast_is_preserved_and_the_switches_are_stable() {
        for seed in 401..=464 {
            let start = super::super::gaussian(seed, 12);
            let earlier = super::super::forecast(&start);
            let full = forecast(&start);
            let fine = predict(&start, 0.02);
            for (i, expected) in [earlier.first, earlier.second].iter().enumerate() {
                let event = full[i].unwrap();
                assert_eq!(key(full[i]), key(Some(*expected)));
                assert!((event.time - expected.time).abs() < 1e-10);
            }
            for (event, other) in full.into_iter().zip(fine) {
                assert_eq!(key(event), key(other));
                if let (Some(x), Some(y)) = (event, other) {
                    assert!((x.time / y.time - 1.).abs() < 0.0001);
                }
            }
        }
    }
}
