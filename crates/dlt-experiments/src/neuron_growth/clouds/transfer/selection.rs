//! Rescore a first-arrival prediction on examples excluded from its selection.
//! Population information is available only in the outer scoring function.
use super::{CUBIC, Contrast, Law, Proxy, Sample, Unit, contribution, mean_gain, start};
use dlt_figures::rng::Rng;

#[derive(Clone, Copy)]
struct Feature {
    index: Option<usize>,
    weights: Unit,
}

fn choose(data: &Sample, candidates: &[(usize, Unit)], fine: bool) -> Feature {
    let (step, cutoff) = if fine { (0.02, 2048.) } else { (0.04, 1024.) };
    match data.field(&data.y).race(candidates, 0., step, cutoff) {
        Some(e) => Feature {
            index: Some(e.neuron),
            weights: Proxy::new(data, e, &[]).contrast.h,
        },
        None => Feature {
            index: None,
            weights: [0.; 4],
        },
    }
}

fn point(data: &Sample, i: usize, h: Feature) -> f64 {
    let v = contribution(h.weights, data.x[i]);
    v * (data.y[i] - 0.5 * v)
}

const SPLITS: usize = 32;

struct Split {
    features: [Feature; 2],
    score: f64,
}

fn split(data: &Sample, order: &[usize], candidates: &[(usize, Unit)], fine: bool) -> Split {
    let half = order.len() / 2;
    let mut score = 0.;
    let features = std::array::from_fn(|k| {
        let retained = &order[k * half..(k + 1) * half];
        let fit = Sample {
            x: retained.iter().map(|&i| data.x[i]).collect(),
            y: retained.iter().map(|&i| data.y[i]).collect(),
        };
        let feature = choose(&fit, candidates, fine);
        for &i in &order[(1 - k) * half..(2 - k) * half] {
            score += point(data, i, feature);
        }
        feature
    });
    Split {
        features,
        score: score / order.len() as f64,
    }
}

struct Forecast {
    full: Feature,
    deleted: Vec<Feature>,
    leave_one_out: f64,
    fixed_index: f64,
    halves: f64,
    splits: Vec<Split>,
}

fn forecast(data: &Sample, initial: &[Unit], fine: bool, rng: &mut Rng) -> Forecast {
    let all: Vec<_> = initial.iter().copied().enumerate().collect();
    let full = choose(data, &all, fine);
    let n = data.y.len();
    let mut deleted = Vec::with_capacity(n);
    let mut leave_one_out = 0.;
    let mut fixed_index = 0.;
    for i in 0..n {
        let mut fit = Sample {
            x: data.x.clone(),
            y: data.y.clone(),
        };
        fit.x.remove(i);
        fit.y.remove(i);
        let feature = choose(&fit, &all, fine);
        deleted.push(feature);
        leave_one_out += point(data, i, feature);
        // The fixed index leaks the full competition's choice. It is a control.
        if let Some(j) = full.index {
            let fixed = if feature.index == Some(j) {
                feature
            } else {
                choose(&fit, &all[j..=j], fine)
            };
            fixed_index += point(data, i, fixed);
        }
    }
    let halves = split(data, &(0..n).collect::<Vec<_>>(), &all, fine).score;
    let mut splits = Vec::with_capacity(SPLITS);
    for _ in 0..SPLITS {
        let mut order: Vec<_> = (0..n).collect();
        for i in (1..n).rev() {
            let j = (rng.uniform() * (i + 1) as f64) as usize;
            order.swap(i, j);
        }
        splits.push(split(data, &order, &all, fine));
    }
    Forecast {
        full,
        deleted,
        leave_one_out: leave_one_out / n as f64,
        fixed_index: fixed_index / n as f64,
        halves,
        splits,
    }
}

#[derive(Debug)]
pub struct Evaluation {
    pub predicted: Option<usize>,
    pub training: f64,
    pub leave_one_out: f64,
    pub fixed_index: f64,
    pub halves: f64,
    pub switches: usize,
    pub absent: usize,
    pub population: f64,
    pub deleted_population: f64,
    pub observed: Option<(usize, f64, f64)>,
    pub first_split: f64,
    pub repeated: f64,
    pub half_population: f64,
    pub split_variance: f64,
}

pub fn evaluate(case: &str, n: usize, seed: u64, step: f64) -> Evaluation {
    assert!(n >= 4 && n.is_multiple_of(2) && step > 0.);
    let law = Law::named(case);
    let train = law.draw(n, seed);
    let units = start(seed);
    let f = forecast(&train, &units, step < 0.5, &mut Rng::new(70_000 + seed));
    let repeated = f.splits.iter().map(|s| s.score).sum::<f64>() / SPLITS as f64;
    let exact = |h: Feature| Contrast::new(h.weights, &[]).exact(law);
    let mut observed = None;
    train.train_with_crossings(&units, CUBIC, 0.04, step, 1, |e, state| {
        let mut g = state.to_vec();
        let h = g.swap_remove(e.neuron);
        observed = Some((e.neuron, Contrast::new(h, &g).exact(law), mean_gain(&train, h, &g)));
    });
    Evaluation {
        predicted: f.full.index,
        training: mean_gain(&train, f.full.weights, &[]),
        leave_one_out: f.leave_one_out,
        fixed_index: f.fixed_index,
        halves: f.halves,
        switches: f.deleted.iter().filter(|h| h.index != f.full.index).count(),
        absent: f.deleted.iter().filter(|h| h.index.is_none()).count(),
        population: exact(f.full),
        deleted_population: f.deleted.iter().copied().map(exact).sum::<f64>() / n as f64,
        observed,
        first_split: f.splits[0].score,
        repeated,
        half_population: f.splits.iter().flat_map(|s| s.features).map(exact).sum::<f64>() / (2 * SPLITS) as f64,
        split_variance: f.splits.iter().map(|s| (s.score - repeated).powi(2)).sum::<f64>() / (SPLITS - 1) as f64,
    }
}

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "neuron-selection-bias",
    title: "Does scoring a neuron on points excluded from its selection remove optimism?",
    file: file!(),
    method: "For seeds 8501–8516 and separately 8601–8616, reuse each width-eight Gaussian start on two 64-point samples. Use the spherical cubic first crossing from neuron-test-effect with scale 0.04, step factor 0.6, cutoff 1024, horizon six and training RMS 0.05. Use axis parity with an independent fair sign and 45-degree parity with sign mean 0.25. Draw normalized Gaussian inputs and uniform sign draws at seed plus 10000 and 20000, retaining the parity sign below its positive probability. Fit each predicted first feature from the unscaled start by the leading equations on the fitting points alone. Score on that sample or delete each point, reselect and score on it. Also swap halves for each of 32 Fisher–Yates shuffles at seed plus 70000. Missing forecasts contribute zero. The first block averages signed gain errors against the exact full forecast gain and counts sign matches at the actual first crossing. The second takes root mean squared errors against the full forecast gain, giving each task and seed equal weight.",
    run: experiment,
};

fn experiment() -> Vec<Finding> {
    let mut signed = [0.; 3];
    let mut squared = [0.; 3];
    let mut hits = [0; 2];
    let mut seen = 0;
    for case in ["random", "weak"] {
        for seed in 8501..=8516 {
            let a = evaluate(case, 64, seed, 0.6);
            for (sum, est) in signed.iter_mut().zip([a.training, a.leave_one_out, a.fixed_index]) {
                *sum += est - a.population;
            }
            if let (Some(_), Some((_, gain, _))) = (a.predicted, a.observed) {
                seen += 1;
                for (count, est) in hits.iter_mut().zip([a.training, a.leave_one_out]) {
                    *count += usize::from((est > 0.) == (gain > 0.));
                }
            }
            let b = evaluate(case, 64, seed + 100, 0.6);
            for (sum, est) in squared.iter_mut().zip([b.leave_one_out, b.first_split, b.repeated]) {
                *sum += (est - b.population).powi(2);
            }
        }
    }
    let finding = |name: &str, value: f64, expected: f64, within: f64| Finding {
        name: name.to_string(),
        value,
        expected: Expected::Near { value: expected, within },
    };
    let error = |name: &str, value: f64, expected: f64| finding(name, value, expected, 0.0000005);
    vec![
        error("Training mean signed error", signed[0] / 32., 0.009088),
        error("Leave-one-out mean signed error", signed[1] / 32., -0.001104),
        error("Fixed-index mean signed error", signed[2] / 32., 0.003377),
        finding("Paired crossings", seen as f64, 32., 0.),
        finding("Training signs right", hits[0] as f64, 13., 0.),
        finding("Leave-one-out signs right", hits[1] as f64, 18., 0.),
        error(
            "New starts, leave-one-out root mean squared error",
            (squared[0] / 32.).sqrt(),
            0.014837,
        ),
        error(
            "New starts, first split root mean squared error",
            (squared[1] / 32.).sqrt(),
            0.007780,
        ),
        error(
            "New starts, repeated splits root mean squared error",
            (squared[2] / 32.).sqrt(),
            0.005067,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deletion_selects_without_the_scored_label_or_input() {
        let mut data = Law::Rotated(0.25).draw(16, 8497);
        let initial = start(8497);
        let fit = |d: &Sample| forecast(d, &initial, false, &mut Rng::new(7));
        let old = fit(&data);
        for i in 0..16 {
            let saved = data.x[i];
            data.x[i] = [1., 0., 0.];
            data.y[i] = -data.y[i];
            let new = fit(&data);
            assert_eq!(new.deleted[i].index, old.deleted[i].index);
            assert_eq!(new.deleted[i].weights, old.deleted[i].weights);
            data.x[i] = saved;
            data.y[i] = -data.y[i];
        }
    }

    #[test]
    fn absent_features_score_zero_in_all_folds() {
        let data = Sample {
            x: vec![[1., 0., 0.]; 8],
            y: vec![1.; 8],
        };
        let f = forecast(&data, &[[0., 0., 1., 0.]; 2], false, &mut Rng::new(5));
        assert!(f.full.index.is_none() && f.deleted.iter().all(|h| h.index.is_none()));
        assert_eq!(f.leave_one_out, 0.);
        assert_eq!(f.fixed_index, 0.);
        assert_eq!(f.halves, 0.);
        assert!(f.splits.iter().all(|s| s.score == 0.));
    }

    #[test]
    fn reversing_the_halves_preserves_the_score() {
        let data = Law::Linear.draw(16, 8498);
        let all: Vec<_> = start(8498).into_iter().enumerate().collect();
        let mut order: Vec<_> = (0..16).collect();
        let a = split(&data, &order, &all, false);
        order.rotate_left(8);
        let b = split(&data, &order, &all, false);
        assert_eq!(a.features[0].weights, b.features[1].weights);
        assert!((a.score - b.score).abs() < 1e-14);
        let held = Sample {
            x: data.x[8..].to_vec(),
            y: data.y[8..].to_vec(),
        };
        let fit = Sample {
            x: data.x[..8].to_vec(),
            y: data.y[..8].to_vec(),
        };
        let direct = mean_gain(&held, a.features[0].weights, &[]) + mean_gain(&fit, a.features[1].weights, &[]);
        assert!((a.score - direct / 2.).abs() < 1e-14);
    }

    #[test]
    fn linear_label_moment_agrees_with_independent_test_examples() {
        let law = Law::Linear;
        let data = law.draw(120_000, 8499);
        let h = [0.7, 0.2, -0.8, 0.51];
        let c = Contrast::new(h, &[]);
        assert!((c.exact(law) - mean_gain(&data, h, &[])).abs() < 0.003);
    }

    #[test]
    fn stopping_after_one_event_preserves_the_measured_network() {
        let a = evaluate("weak", 64, 8499, 0.6);
        let b = super::super::run_pair("weak", 64, 8499, 0.04, 0.6)[0];
        let obs = b.measured.unwrap();
        assert_eq!(a.observed, Some((obs.neuron, obs.exact, obs.training)));
        assert_eq!(a.population, b.predicted.unwrap().oracle);
    }
}
