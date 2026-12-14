//! Compare neurons at the same prescribed time, before the first predicted
//! divergence. The solver uses both trainable layers and the full residuals.

use super::{STEP, Solver, Unit, gaussian, growth_time, predictions, squared_norm};
use crate::{Expected, Experiment, Finding};

pub const GAPS: [f64; 5] = [0.0, 0.1, 1.0, 3.0, 9.0];
pub const SCALES: [f64; 3] = [1e-3, 1e-4, 1e-5];

/// Scaling a four-vector by r divides its leading growth time by r².
/// The first unit gets time 1, all others time 1 + gap * scale.
fn schedule(start: &[Unit], scale: f64, gap: f64) -> Vec<Unit> {
    start
        .iter()
        .enumerate()
        .map(|(i, &unit)| {
            let target = if i == 0 { 1. } else { 1. + gap * scale };
            let factor = (growth_time(unit) / target).sqrt();
            unit.map(|x| x * factor)
        })
        .collect()
}

/// Norms of the individual prediction vectors at a prescribed scaled time.
pub fn norms_at(start: &[Unit], scale: f64, tau: f64, step: f64) -> Vec<f64> {
    units_at(start, scale, tau, step)
        .into_iter()
        .map(|u| squared_norm(&predictions(u)).sqrt())
        .collect()
}

/// Clip the final step to the requested scaled time. No stopping criterion
/// involving a measured output or the predicted contribution ratio is used.
pub(super) fn units_at(start: &[Unit], scale: f64, tau: f64, step: f64) -> Vec<Unit> {
    assert!(!start.is_empty() && scale > 0. && tau >= 0. && step > 0.);
    let mut units: Vec<_> = start.iter().map(|u| u.map(|x| scale * x)).collect();
    let mut solver = Solver::new(units.len());
    let end = tau / (scale * scale);
    let mut time = 0.;
    for _ in 0..10_000 {
        let largest = units.iter().flatten().map(|x| x.abs()).fold(0., f64::max);
        let remaining = end - time;
        let dt = (step / (largest * largest)).min(remaining);
        let next = solver.step(&units, dt);
        units.copy_from_slice(next);
        if dt == remaining {
            return units;
        }
        time += dt;
    }
    panic!("gradient flow did not reach the observation time")
}

/// Inverse participation ratio of nonnegative contributions.
pub fn effective_count(norms: &[f64]) -> f64 {
    let total: f64 = norms.iter().sum();
    assert!(total.is_finite() && total > 0.);
    total * total / norms.iter().map(|x| x * x).sum::<f64>()
}

pub struct Observation {
    /// Norm of the second neuron's predictions divided by that of the first.
    pub ratio: f64,
    /// Inverse sum of squared shares across all units.
    pub effective: f64,
    /// Norm of the first neuron's predictions divided by the squared scale.
    pub first: f64,
}

/// Measure at scaled time 1 − scale for the requested width and gap.
pub fn observe(seed: u64, width: usize, scale: f64, gap: f64, step: f64) -> Observation {
    assert!(width >= 2 && scale > 0. && scale < 1. && gap >= 0. && step > 0.);
    let start = schedule(&gaussian(seed, width), scale, gap);
    let norms = norms_at(&start, scale, 1. - scale, step);
    Observation {
        ratio: norms[1] / norms[0],
        effective: effective_count(&norms),
        first: norms[0] / (scale * scale),
    }
}

/// Limiting second-to-first ratio and effective count for this schedule.
pub fn prediction(width: usize, gap: f64) -> (f64, f64) {
    assert!(width >= 2 && gap >= 0.);
    let ratio = 1. / (1. + gap).powi(2);
    let later = (width - 1) as f64;
    (ratio, (1. + later * ratio).powi(2) / (1. + later * ratio * ratio))
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-competition",
    title: "Contributions of two neurons as their growth times separate",
    method: "On the four unit vertices of a regular tetrahedron with label one, train both layers of a \
        bias-free network with two hidden units, activation z² tanh(z) and a sum readout by gradient flow \
        on half the mean squared loss. For seeds 41 through 48 draw four standard normals per unit, \
        output weight first. Rescale each vector to make its growth time 1 for the first unit and \
        1 + g ε for the second, then multiply both vectors by ε. Use g = 0, 0.1, 1, 3, 9. \
        At scaled time 1 − ε measure the norm of each unit's four predictions. Compare the second norm \
        divided by the first with 1/(1 + g)². Also check the first norm divided by ε² \
        with √61/8 and the effective number of contributors with the count from the two predicted norms. \
        Use ε = 0.001, 0.0001, 0.00001. Use extrapolated midpoint steps of 0.08 divided by the largest \
        squared parameter, clipping the final step. Repeat at half step. Report worst errors over seeds and gaps.",
    file: file!(),
    run,
};

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut step_error = 0.0_f64;
    let limits = [(0.013, 0.014, 0.0041), (0.0017, 0.0018, 0.0005), (0.00021, 0.00022, 0.00006)];
    for (scale, (ratio_bound, first_bound, count_bound)) in SCALES.into_iter().zip(limits) {
        let mut ratio_error = 0.0_f64;
        let mut first_error = 0.0_f64;
        let mut count_error = 0.0_f64;
        for gap in GAPS {
            let (ratio, count) = prediction(2, gap);
            for seed in 41..=48 {
                let obs = observe(seed, 2, scale, gap, STEP);
                let finer = observe(seed, 2, scale, gap, STEP / 2.);
                assert!(obs.ratio.is_finite() && finer.ratio > 0.);
                step_error = step_error.max((obs.ratio / finer.ratio - 1.).abs());
                ratio_error = ratio_error.max((obs.ratio / ratio - 1.).abs());
                first_error = first_error.max((obs.first * 8. / 61f64.sqrt() - 1.).abs());
                count_error = count_error.max((obs.effective - count).abs());
            }
        }
        for (metric, value, bound) in [
            ("Relative error in second-to-first ratio", ratio_error, ratio_bound),
            ("Relative error in first norm divided by ε²", first_error, first_bound),
            ("Absolute error in effective count", count_error, count_bound),
        ] {
            findings.push(Finding {
                name: format!("{metric}, ε = {scale}"),
                value,
                expected: Expected::AtMost(bound),
            });
        }
    }
    findings.push(Finding {
        name: "Relative change in ratio on halving the step, all scales".into(),
        value: step_error,
        expected: Expected::AtMost(5e-8),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prescribed_times_are_realized_without_turning_the_units() {
        let start = gaussian(41, 8);
        for gap in GAPS {
            let scale = 1e-4;
            let units = schedule(&start, scale, gap);
            for (i, &u) in units.iter().enumerate() {
                let t = if i == 0 { 1. } else { 1. + scale * gap };
                assert!((growth_time(u) - t).abs() < 1e-12);
                let factor = (squared_norm(&u) / squared_norm(&start[i])).sqrt();
                for (x, y) in u.iter().zip(start[i]) {
                    assert!((x - y * factor).abs() < 1e-13);
                }
            }
        }
    }

    #[test]
    fn prescribed_time_replays_an_independently_located_crossing() {
        let start = gaussian(49, 4);
        let scale = 0.001;
        let (crossing, tau) = super::super::flow(&start, scale, scale * scale, STEP);
        let norms = norms_at(&start, scale, tau, STEP / 2.);
        for (u, n) in crossing.iter().zip(norms) {
            assert!((n / squared_norm(&predictions(*u)).sqrt() - 1.).abs() < 1e-7);
        }
    }

    #[test]
    fn first_crossing_depends_on_how_many_tied_units_favour_the_same_vertex() {
        // Permuting magnitudes and keeping the sign product fixed preserves T.
        // These ties are exact without having to rescale by a numerical integral.
        let leaders = [
            [-0.6, 0.9, 1.1, 1.3],
            [0.9, -0.6, -1.3, -1.1],
            [1.1, -1.3, -0.6, -0.9],
            [1.3, -1.1, -0.9, -0.6],
        ];
        let time = growth_time(leaders[0]);
        let scale = 1e-5;
        for indices in [vec![0], vec![0, 0, 0, 0], vec![0, 1, 2, 3], vec![0, 0, 1, 2]] {
            let mut start: Vec<_> = indices.iter().map(|&i| leaders[i]).collect();
            let count = start.len() as f64;
            let most = indices.iter().filter(|&&i| i == 0).count() as f64;
            // In units of 1/(3√3), each leader adds 27 to one vertex and −1
            // to the others. The most popular vertex determines the threshold.
            let predicted = ((28. * most - count) / (16. * 3f64.sqrt())).sqrt();
            start.push(leaders[0].map(|x| x / 2.)); // time 4T
            let (crossing, tau) = super::super::flow(&start, scale, scale * scale, STEP);
            let measured = (time - tau) / scale;
            assert!((measured / predicted - 1.).abs() < 0.001, "{indices:?}: {measured} vs {predicted}");
            let norms: Vec<_> = crossing.iter().map(|&u| squared_norm(&predictions(u)).sqrt()).collect();
            let sum: f64 = norms.iter().sum();
            for &n in &norms[..indices.len()] {
                assert!((n / sum - 1. / count).abs() < 0.0001);
            }
            assert!(norms[indices.len()] / sum < 1e-7);
        }
    }

    #[test]
    fn effective_count_is_invariant_to_a_common_rescaling() {
        assert_eq!(effective_count(&[0., 2., 0.]), 1.);
        assert_eq!(effective_count(&[2.; 4]), 4.);
        assert_eq!(prediction(4, 0.), (1., 4.));
        let (ratio, count) = prediction(2, 1.);
        assert_eq!(ratio, 0.25);
        assert_eq!(count, effective_count(&[4., 1.]));
    }
}
