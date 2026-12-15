//! Vary the biases while keeping the initial function identically zero.
//! All four runs see exactly the same training examples in the same order.
use super::*;

const HORIZON: usize = 240;
pub const CENSORED: usize = HORIZON + 1;

#[derive(Debug)]
pub struct Run {
    pub time: usize,
    pub forecast: Option<usize>,
    pub norm_squared: f64,
    pub gradient_squared: f64,
    pub contrast_squared: f64,
}

pub const NAMES: [&str; 4] = ["zero", "suppress", "reinforce", "cancel_all"];

fn run(sample: &Sample, n: usize, biases: [f64; 4], direction: Option<([f64; 4], f64)>) -> Run {
    let mut model = start();
    for (u, b) in model.iter_mut().zip(biases) {
        u.b = b;
    }
    assert_eq!(gain(&model), 0.);
    // At zero readout, only readout gradients can be nonzero.
    let initial = force(&model, sample).map(|u| u.a);
    let level = 1. / (n as f64).sqrt();
    let prediction = direction.map(|(v, gram)| {
        let kappa = instability(gram);
        let projected = norm2(v) / (1. + (MIXED / kappa).powi(2));
        (1..=HORIZON).find(|&t| forecast(projected, kappa, t) >= level).unwrap_or(CENSORED)
    });
    let mut time = CENSORED;
    for t in 1..=HORIZON {
        step(&mut model, sample);
        let g = gain(&model);
        assert!(g.is_finite());
        if g >= level {
            time = t;
            break;
        }
    }
    Run {
        time,
        forecast: prediction,
        norm_squared: norm2(biases),
        gradient_squared: norm2(initial),
        contrast_squared: norm2(contrast(initial)),
    }
}

/// Solve for zero gradient with all training and population gates fixed.
/// Failure of the gate check leaves this particular construction undecided.
pub fn stationary(sample: &Sample) -> Option<Model> {
    let mut model = start();
    let h = force(&model, sample);
    for (u, v) in model.iter_mut().zip(h) {
        let d: f64 = (0..8).filter(|&i| linear(u, signs(i)) > 0.).map(|i| sample.moment[i] * 0.5).sum();
        if d == 0. {
            return None;
        }
        let b = -v.a / d;
        for i in 0..8 {
            let z = linear(u, signs(i));
            if z * (z + b) <= 0. {
                return None;
            }
        }
        u.b = b;
    }
    Some(model)
}

pub fn paired(sample: &Sample, n: usize) -> ([Run; 4], Option<f64>) {
    let h = force(&start(), sample).map(|u| u.a);
    let u = contrast(h);
    let mean = h.iter().sum::<f64>() / 4.;
    let runs = [
        run(sample, n, [0.; 4], Some((u, CONTRAST))),
        run(sample, n, u.map(|x| -x / MIXED), Some(([mean; 4], COMMON))),
        run(sample, n, u.map(|x| x / MIXED), Some((u.map(|x| 2. * x), CONTRAST))),
        run(sample, n, h.map(|x| -x / MIXED), None),
    ];
    let residual = stationary(sample).map(|model| {
        force(&model, sample)
            .iter()
            .flat_map(|v| [v.a, v.b, v.w[0], v.w[1], v.w[2]])
            .map(f64::abs)
            .fold(0., f64::max)
    });
    (runs, residual)
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "parity-bias-intervention",
    title: "How long do matched hidden bias changes delay or advance the first gain?",
    file: file!(),
    method: "For seeds 210001 through 210064 use prefixes of 16384 and 262144 examples. \
        At each draw use eight times the first uniform rounded down as a mask of negative coordinates, \
        and flip their product for a second uniform below 1/4. Start four rectifiers at the positive-product \
        vertices, with inner products divided by √3, zero readout and output sum divided by 2. \
        At zero biases take the negative sample readout gradient h. Try zero biases, 16 times its \
        centered part, minus that same vector and 16 times h. Train all parameters at step 4 on \
        half mean squared error on the whole sample until the first gain of 1/√n or 240 steps. \
        Measure the fraction of predictable loss recovered over all eight vertices against half the parity. \
        Code missed crossings as 241. Count paired delays and average times and absolute forecast errors. \
        Separately solve each affine readout-gradient equation for the bias, require all gates to keep \
        their signs, count valid solutions and check the largest initial derivative in absolute value.",
    run: measurements,
};

fn measurements() -> Vec<Finding> {
    let sizes = [16384, 262144];
    let mut totals = [[0usize; 10]; 2];
    let mut largest = 0f64;
    for seed in 210001..=210064 {
        Sample::prefixes(seed, &sizes, |n, sample| {
            let row = &mut totals[sizes.binary_search(&n).unwrap()];
            let (runs, residual) = paired(sample, n);
            for (j, r) in runs.iter().enumerate() {
                row[j] += r.time;
                if let Some(prediction) = r.forecast {
                    row[4 + j] += r.time.abs_diff(prediction);
                }
                row[7] += usize::from(r.time == CENSORED);
            }
            row[8] += usize::from(runs[1].time > runs[2].time);
            if let Some(x) = residual {
                row[9] += 1;
                largest = largest.max(x);
            }
        });
    }
    let expected = [
        [1074, 2098, 691, 2719, 128, 696, 125, 0, 64, 64],
        [1412, 2863, 1037, 4061, 90, 343, 69, 0, 64, 64],
    ];
    let labels = [
        "zero, time",
        "suppress, time",
        "reinforce, time",
        "cancel to first order, time",
        "zero, error",
        "suppress, error",
        "reinforce, error",
        "misses over four choices",
        "suppression later than reinforcement",
        "valid exact cancellations",
    ];
    let mut out = vec![];
    for ((n, row), target) in sizes.into_iter().zip(totals).zip(expected) {
        for (i, name) in labels.iter().enumerate() {
            let divisor = if i < 7 { 64. } else { 1. };
            out.push(Finding {
                name: format!("{n} examples, {name}"),
                value: row[i] as f64 / divisor,
                expected: Expected::Near {
                    value: target[i] as f64 / divisor,
                    within: 0.,
                },
            });
        }
    }
    out.push(Finding {
        name: "Largest absolute derivative after exact cancellation".into(),
        value: largest,
        expected: Expected::AtMost(1e-12),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_cancellation_rejects_zero_slopes_and_gate_changes() {
        let sample = Sample {
            mass: [1. / 8.; 8],
            moment: [0.; 8],
        };
        assert!(stationary(&sample).is_none());
        // With just the matching positive vertex, the bias solution would land on a kink.
        let mut one = Sample {
            mass: [0.; 8],
            moment: [0.; 8],
        };
        one.mass[0] = 1.;
        one.moment[0] = 1.;
        assert!(stationary(&one).is_none());
    }

    #[test]
    fn interventions_have_the_same_outputs_but_different_initial_gradients() {
        Sample::prefixes(99212, &[32768], |n, sample| {
            let (runs, residual) = paired(sample, n);
            assert_eq!(runs[1].norm_squared, runs[2].norm_squared);
            assert!(residual.unwrap() < 1e-12);
            let h = force(&start(), sample).map(|u| u.a);
            for sign in [-1., 1.] {
                let mut model = start();
                for (u, hj) in model.iter_mut().zip(contrast(h)) {
                    u.b = sign * 16. * hj;
                }
                for i in 0..8 {
                    assert_eq!(predict(&model, i), 0.);
                }
                let mixed = force(&model, sample);
                for j in 0..4 {
                    let dj = (0..8)
                        .filter(|&i| linear(&start()[j], signs(i)) > 0.)
                        .map(|i| sample.moment[i] / 2.)
                        .sum::<f64>();
                    assert!((mixed[j].a - h[j] - model[j].b * dj).abs() < 1e-14);
                }
            }
        });
    }
}
