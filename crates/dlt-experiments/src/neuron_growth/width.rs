//! Follow Gaussian starts to one initialization scale before the earliest
//! growth time. Keep the signs when summing individual prediction vectors.
use super::{
    STEP,
    competition::{effective_count, units_at},
    gaussian, growth_time, predictions, squared_norm,
};
use crate::{Expected, Experiment, Finding};

/// Contributions are divided by ε². Times are on the scaled clock τ = ε²t.
pub struct Observation {
    pub first: f64,
    pub gap: f64,
    /// Norm of the prediction of the unit with the least growth time.
    pub leader: f64,
    /// Sum of the other units’ prediction norms.
    pub others: f64,
    /// Norm of the other units’ combined prediction.
    pub net: f64,
    /// Signed mean of the combined prediction over the four inputs.
    pub others_mean: f64,
    pub largest_other: f64,
    pub effective: f64,
}

pub fn observe(seed: u64, width: usize, scale: f64, step: f64) -> Observation {
    assert!(width >= 2 && scale > 0.);
    let start = gaussian(seed, width);
    let (mut leader, mut first, mut second) = (0, f64::INFINITY, f64::INFINITY);
    for (i, &u) in start.iter().enumerate() {
        let t = growth_time(u);
        if t < first {
            second = first;
            first = t;
            leader = i;
        } else if t < second {
            second = t;
        }
    }
    assert!(
        first > scale,
        "observation before training at width {width}, seed {seed}, scale {scale}"
    );
    let units = units_at(&start, scale, first - scale, step);
    let mut sum = [0.; 4];
    let mut others = 0.;
    let mut largest_other = 0.0_f64;
    let mut norms = Vec::with_capacity(width);
    let mut leading = 0.;
    for (i, &u) in units.iter().enumerate() {
        let v = predictions(u).map(|x| x / (scale * scale));
        let norm = squared_norm(&v).sqrt();
        norms.push(norm);
        if i == leader {
            leading = norm;
        } else {
            others += norm;
            largest_other = largest_other.max(norm);
            for (slot, x) in sum.iter_mut().zip(v) {
                *slot += x;
            }
        }
    }
    Observation {
        first,
        gap: second - first,
        leader: leading,
        others,
        net: squared_norm(&sum).sqrt(),
        others_mean: sum.iter().sum::<f64>() / 4.,
        largest_other,
        effective: effective_count(&norms),
    }
}

/// Times use the scaled clock. Predictions are divided by the threshold ε².
pub struct Crossing {
    pub initial: f64,
    pub scaled_time: f64,
    pub largest: f64,
    pub smallest_output: f64,
}

/// Measure the size of the largest individual prediction at first crossing.
/// If already above threshold, return the starting measurements at time zero.
pub fn crossing(seed: u64, width: usize, scale: f64, step: f64) -> Crossing {
    assert!(width >= 2 && scale > 0.);
    let start = gaussian(seed, width);
    let threshold = scale * scale;
    let initial_units: Vec<_> = start.iter().map(|u| u.map(|x| x * scale)).collect();
    let at_start = super::output(&initial_units);
    let (units, scaled_time) = if at_start >= threshold {
        (initial_units, 0.)
    } else {
        super::flow(&start, scale, threshold, step)
    };
    let largest = units
        .iter()
        .map(|&u| predictions(u).into_iter().map(f64::abs).fold(0., f64::max))
        .fold(0., f64::max);
    Crossing {
        initial: at_start / threshold,
        scaled_time,
        largest: largest / threshold,
        smallest_output: super::outputs(&units).into_iter().fold(f64::INFINITY, f64::min) / threshold,
    }
}

/// κ = 4 c m ε² / log m, with c = 2/√3.
pub fn crossing_scale(width: usize, kappa: f64) -> f64 {
    assert!(width >= 2 && kappa > 0.);
    let m = width as f64;
    (kappa * m.ln() * 3f64.sqrt() / (8. * m)).sqrt()
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-width-transition",
    title: "Individual and combined predictions on the tetrahedron as the initialization scale changes",
    method: "Use independent Gaussian starts in a two-layer network without biases on the four unit tetrahedral inputs, \
        label one, activation z² tanh(z) and sum readout. Train both layers by gradient flow on half the mean \
        squared loss, extrapolated midpoint step 0.08 divided by the largest squared parameter. At width 512 \
        and m ε² = 0.04, use seeds 81 through 84. Stop one ε before the minimum growth time in scaled time. \
        Compare the norm of the sum of the remaining units with the sum of their norms. At width 2048 \
        use seeds 121 through 124 and the same draws at κ = 0.25 and 2, where κ = 8 m ε²/(√3 log m). \
        Stop at the first maximum absolute output of ε² by 32 bisections. Compare the largest absolute \
        individual prediction across units and inputs divided by ε². Report extremes over the seeds.",
    file: file!(),
    run,
};

fn run() -> Vec<Finding> {
    let mut net_ratio = 0.0_f64;
    let mut others = f64::INFINITY;
    let mut count = f64::INFINITY;
    for seed in 81..=84 {
        let o = observe(seed, 512, (0.04_f64 / 512.).sqrt(), STEP);
        assert!(o.others > 0. && o.net.is_finite() && o.effective.is_finite());
        net_ratio = net_ratio.max(o.net / o.others);
        others = others.min(o.others);
        count = count.min(o.effective);
    }
    let mut min_decrease = f64::INFINITY;
    let mut high = 0.0_f64;
    let mut low = f64::INFINITY;
    for seed in 121..=124 {
        let [small, large] = [0.25, 2.].map(|k| crossing(seed, 2048, crossing_scale(2048, k), STEP));
        for o in [&small, &large] {
            assert!(o.initial < 1. && o.scaled_time > 0. && o.largest.is_finite());
        }
        low = low.min(small.largest);
        high = high.max(large.largest);
        min_decrease = min_decrease.min(small.largest - large.largest);
    }
    [
        (
            "Width 512, minimum sum of norms excluding the leader divided by ε²",
            others,
            Expected::AtLeast(0.20),
        ),
        (
            "Width 512, maximum norm of sum divided by sum of norms excluding the leader",
            net_ratio,
            Expected::AtMost(0.55),
        ),
        (
            "Width 512, minimum effective count including the leader",
            count,
            Expected::AtLeast(1.47),
        ),
        (
            "Width 2048, minimum largest individual prediction relative to threshold at κ = 0.25",
            low,
            Expected::AtLeast(0.33),
        ),
        (
            "Width 2048, maximum largest individual prediction relative to threshold at κ = 2",
            high,
            Expected::AtMost(0.40),
        ),
        (
            "Width 2048, minimum paired decrease relative to threshold",
            min_decrease,
            Expected::AtLeast(0.20),
        ),
    ]
    .into_iter()
    .map(|(name, value, expected)| Finding {
        name: name.into(),
        value,
        expected,
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decomposition_matches_a_finer_integration_and_the_triangle_inequality() {
        let scale = 0.005;
        let start = gaussian(202, 64);
        let a = observe(202, 64, scale, STEP);
        let norms = super::super::competition::norms_at(&start, scale, a.first - scale, STEP / 2.);
        assert!(a.net <= a.others && a.net >= 2. * a.others_mean.abs() - 1e-12);
        assert!(a.largest_other <= a.others);
        assert!((a.effective - effective_count(&norms)).abs() < 1e-6);
        assert!(((a.leader + a.others) * scale * scale / norms.iter().sum::<f64>() - 1.).abs() < 1e-6);
    }

    #[test]
    fn crossing_is_stable_on_step_refinement_and_records_initial_exceedance() {
        let scale = crossing_scale(128, 0.25);
        let a = crossing(121, 128, scale, STEP);
        let b = crossing(121, 128, scale, STEP / 2.);
        assert!(a.scaled_time > 0. && (a.scaled_time - b.scaled_time).abs() < 1e-7);
        assert!((a.largest - b.largest).abs() < 1e-6);
        let at_start = crossing(121, 128, 1., STEP);
        assert!(at_start.initial >= 1. && at_start.scaled_time == 0.);
    }
}
