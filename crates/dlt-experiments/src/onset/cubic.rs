//! Predict which way the quadratic forecast misses using the training
//! loss's third derivative at the realized start.
use super::{bias::CENSORED, quadratic::Direction, *};

#[derive(Clone, Copy, Debug)]
pub struct Diagnostic {
    pub drop: f64,
    pub scores: [f64; 3],
    pub norm: f64,
    pub growth: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    pub time: usize,
    pub predictions: [usize; 4],
    pub diagnostic: Option<Diagnostic>,
}

// For a fixed activation pattern the prediction along a displacement is
// g r + q r². The coefficient of r³ in the empirical half squared error
// is therefore the sample mean of g q.
fn cubic(model: &Model, sample: &Sample, mixed: &[[f64; 4]; 4], z: &Direction<'_>) -> f64 {
    let mut total = 0.;
    for i in 0..8 {
        let x = signs(i);
        let mut g = 0.;
        let mut q = 0.;
        for (j, (u, c)) in model.iter().zip(mixed).enumerate() {
            let arg = linear(u, x);
            if arg > 0. {
                let scale = 0.5 * z.readout[j];
                g += scale * arg;
                let slope = c[0] + SCALE * (c[1] * x[0] + c[2] * x[1] + c[3] * x[2]);
                q += scale * slope * z.hidden_multiplier[j];
            }
        }
        total += sample.mass[i] * g * q;
    }
    total
}

fn run(mut model: Model, sample: &Sample, level: f64) -> Outcome {
    let (expansion, mixed) = data::blocks(&model, sample);
    let mut predictions = [CENSORED; 4];
    let mut diagnostic = None;
    expansion.visit(RATE, CENSORED - 1, |t, z| {
        let scores = z.scores(RATE, cubic(&model, sample, &mixed, &z));
        let fourth = z.positive(scores[2] - scores[0]);
        for (slot, value) in predictions.iter_mut().zip(scores.into_iter().chain([fourth])) {
            assert!(value.is_finite());
            if *slot == CENSORED && value >= level {
                *slot = t;
            }
        }
        if predictions[0] == t {
            diagnostic = Some(Diagnostic {
                drop: 0.,
                scores,
                norm: z.squared_norm.sqrt(),
                growth: z.growth(RATE),
            });
        }
        !predictions.contains(&CENSORED)
    });
    let mut time = CENSORED;
    for t in 1..CENSORED {
        step(&mut model, sample);
        let drop = 0.5 * SIGNAL.powi(2) * gain(&model);
        assert!(drop.is_finite());
        if drop >= level && time == CENSORED {
            time = t;
        }
        if t == predictions[0] {
            diagnostic.as_mut().unwrap().drop = drop;
        }
        if time < CENSORED && (predictions[0] == CENSORED || t >= predictions[0]) {
            break;
        }
    }
    Outcome {
        time,
        predictions,
        diagnostic,
    }
}

pub fn paired(sample: &Sample, n: usize) -> (f64, [Outcome; 4]) {
    let h = force(&start(), sample).map(|u| u.a);
    let u = contrast(h);
    let level = 0.125 / (n as f64).sqrt();
    let runs = [[0.; 4], u.map(|v| 16. * v), u.map(|v| -16. * v), h.map(|v| 16. * v)].map(|offset| {
        let mut model = start();
        for (unit, b) in model.iter_mut().zip(offset) {
            unit.b = b;
        }
        run(model, sample, level)
    });
    // At each vertex the four scaled rectifiers sum to √3/2.
    // Sum dyadic label masses before scaling so a balance is exactly zero.
    let reference = 1.5 * SCALE * sample.moment.iter().sum::<f64>();
    (reference, runs)
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "parity-cubic-correction",
    title: "Does the sign of the initial readout force predict which way the quadratic forecast misses?",
    file: file!(),
    method: "For seeds 230001 through 230064 take prefixes of 16384 and 262144 examples. \
        For 231001 through 231064 take 262144 only. Draw the negative-coordinate mask from \
        the floor of eight times a uniform, flip the product of three signs with probability 1/4 \
        using a second uniform. Start the four rectifiers at the positive-product vertices with \
        inner products divided by √3, output by 2 and zero readout. Set biases to 16 times the \
        centered initial negative readout gradient. Train all parameters by full-batch gradient \
        descent with step 4 on half mean squared error. Record the first drop of 1/(8√n) against \
        half the parity over the eight vertices. Predict crossings with the affine recurrence \
        from the initial training gradient and Hessian and the known bias shift. In the first \
        series compare the quadratic forecast, the risk-only and full cubic corrections. In \
        the second compare quadratic, full cubic and positive continuation. Count sign matches \
        between quadratic time minus observed time and sample mean label, excluding ties, zeros \
        and misses. Report total absolute timing errors and miss counts with 241 for a miss \
        at 240 updates.",
    run: measurements,
};

fn measurements() -> Vec<Finding> {
    let mut out = vec![];
    for (first, n, targets) in [
        (230001, 16384, [0, 59, 374, 1652, 4949, 0, 7, 23]),
        (230001, 262144, [0, 64, 213, 139, 4932, 0, 0, 22]),
        (231001, 262144, [0, 0, 223, 5278, 51, 0, 21, 0]),
    ] {
        let second = first == 231001;
        let picks = if second { [0, 2, 3] } else { [0, 1, 2] };
        let mut row = [0usize; 8];
        for seed in first..first + 64 {
            Sample::prefixes(seed, &[n], |_, sample| {
                let (reference, runs) = paired(sample, n);
                let r = runs[1];
                row[0] += usize::from(r.time == CENSORED);
                let predicted = r.predictions[0];
                if !second && predicted < CENSORED && r.time < CENSORED && reference * (predicted as f64 - r.time as f64) > 0. {
                    row[1] += 1;
                }
                for (k, i) in picks.into_iter().enumerate() {
                    row[2 + k] += r.time.abs_diff(r.predictions[i]);
                    row[5 + k] += usize::from(r.predictions[i] == CENSORED);
                }
            });
        }
        let mut labels = vec!["actual misses".to_string(), "sign matches".to_string()];
        for metric in ["total absolute error", "misses"] {
            for i in picks {
                let name = ["quadratic", "risk only", "full cubic", "positive continuation"][i];
                labels.push(format!("{name}, {metric}"));
            }
        }
        for (j, name) in labels.into_iter().enumerate() {
            if second && j == 1 {
                continue;
            }
            out.push(Finding {
                name: format!("First seed {first}, {n} examples, {name}"),
                value: row[j] as f64,
                expected: Expected::Near {
                    value: targets[j] as f64,
                    within: 0.,
                },
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balanced_sample_gets_no_sign() {
        Sample::prefixes(230028, &[16384], |n, sample| {
            let (reference, _) = paired(sample, n);
            assert_eq!(reference, 0.);
        });
    }

    #[test]
    fn third_order_coefficient_matches_direct_loss_evaluations() {
        // Nonuniform label moments make the hidden directions and
        // readout-weight terms different for the four units.
        Sample::prefixes(9842, &[8192], |_, sample| {
            let mut model = start();
            model[0].b = 0.1;
            let (_, mixed) = data::blocks(&model, sample);
            let z = Direction {
                readout: &[0.6, -0.2, 1.5, -0.7],
                hidden_multiplier: &[0.8, 0.6, 1.2, 1.],
                squared_norm: 0.,
                quadratic: 0.,
                anchored: 0.,
                training: 0.,
            };
            let eval = |r: f64| {
                let mut shifted = model;
                for (j, u) in shifted.iter_mut().enumerate() {
                    u.a += r * z.readout[j];
                    let f = r * z.hidden_multiplier[j];
                    u.b += f * mixed[j][0];
                    for (v, c) in u.w.iter_mut().zip(&mixed[j][1..]) {
                        *v += f * c;
                    }
                }
                (0..8)
                    .map(|i| {
                        for (u, v) in model.iter().zip(shifted) {
                            assert!(linear(u, signs(i)) * linear(&v, signs(i)) > 0.);
                        }
                        let f = predict(&shifted, i);
                        0.5 * sample.mass[i] * (1. + f * f) - f * sample.moment[i]
                    })
                    .sum::<f64>()
            };
            let direct = (eval(2.) - 2. * eval(1.) + 2. * eval(-1.) - eval(-2.)) / 12.;
            assert!(direct.abs() > 1e-6);
            assert!((direct - cubic(&model, sample, &mixed, &z)).abs() < 1e-13);
        });
    }

    #[test]
    fn positive_continuation_increases_on_rays_without_an_offset() {
        for h in [-1., 1.] {
            let mut previous = 0.;
            for i in -20..=20 {
                let r = 2f64.powi(i);
                let z = Direction {
                    readout: &[],
                    hidden_multiplier: &[],
                    squared_norm: r * r,
                    quadratic: r * r,
                    anchored: r * r,
                    training: 0.,
                };
                let value = z.positive(h * r.powi(3));
                assert!(value > previous);
                previous = value;
            }
        }
    }
}
