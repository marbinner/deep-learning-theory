//! Population gains predicted using the training gradient and Hessian only.
use super::{
    bias::CENSORED,
    quadratic::{Expansion, Forecast},
    *,
};

pub(super) fn blocks(model: &Model, sample: &Sample) -> (Expansion, [[f64; 4]; 4]) {
    let mut gram = vec![0.; 16];
    let mut mixed = [[0.; 4]; 4];
    for i in 0..8 {
        let x = signs(i);
        let features = model.map(|u| 0.5 * linear(&u, x).max(0.));
        for (j, row) in gram.chunks_exact_mut(4).enumerate() {
            for (entry, f) in row.iter_mut().zip(features) {
                *entry += sample.mass[i] * features[j] * f;
            }
            if features[j] > 0. {
                let d = sample.moment[i] * 0.5;
                mixed[j][0] += d;
                for (v, value) in mixed[j][1..].iter_mut().zip(x) {
                    *v += d * value * SCALE;
                }
            }
        }
    }
    (
        Expansion {
            force: force(model, sample).map(|v| v.a).to_vec(),
            gram,
            strength: mixed.map(norm2).to_vec(),
            offset: mixed.iter().zip(model).map(|(c, u)| c[0] * u.b).collect(),
        },
        mixed,
    )
}

fn expansion(model: &Model, sample: &Sample) -> Expansion {
    blocks(model, sample).0
}

#[derive(Debug, Clone, Copy)]
pub struct Outcome {
    pub observed: usize,
    pub prediction: Forecast,
}

pub const LEVELS: [&str; 2] = ["root", "inverse"];

pub fn paired(sample: &Sample, n: usize) -> [[Outcome; 2]; 4] {
    let h = force(&start(), sample).map(|u| u.a);
    let u = contrast(h);
    let n = n as f64;
    let levels = [0.125 / n.sqrt(), 0.125 / n];
    [[0.; 4], u.map(|v| 16. * v), u.map(|v| -16. * v), h.map(|v| 16. * v)].map(|offset| {
        let mut model = start();
        for (unit, b) in model.iter_mut().zip(offset) {
            unit.b = b;
        }
        let forecast = expansion(&model, sample).predict(RATE, levels, CENSORED - 1);
        let mut result = forecast.map(|prediction| Outcome {
            observed: CENSORED,
            prediction,
        });
        for t in 1..CENSORED {
            step(&mut model, sample);
            let drop = 0.5 * SIGNAL.powi(2) * gain(&model);
            assert!(drop.is_finite());
            for (row, r) in result.iter_mut().zip(levels) {
                if row.observed == CENSORED && drop >= r {
                    row.observed = t;
                }
            }
            if result[0].observed < CENSORED {
                break;
            }
        }
        result
    })
}

pub static EXPERIMENT: Experiment = Experiment {
    id: "parity-forecast-from-training",
    title: "Can the training gradient and Hessian predict the first population gain?",
    file: file!(),
    method: "Use seeds 220001 through 220064, prefixes of 16384 and 262144 examples. \
        Draw a uniform sign triple by the bits of the floor of eight times a uniform, \
        then flip its product for a second uniform below 1/4. Start the four rectifiers \
        at the positive-product vertices, inner products scaled by 1/√3, output by 1/2 \
        and zero readout. With h the negative training readout gradient at zero biases, \
        try zero biases, 16 times centered h, its negative and 16 times h. \
        Train all parameters at step 4 on the full sample half mean squared error. \
        At each start iterate the affine update with its training gradient and Hessian \
        fixed. Forecast the drop from the negative Hessian quadratic form divided by two, \
        alone, adding its cross term with the initial shift, or adding the training linear term. \
        Compare first crossings of 1/(8√n) and 1/(8n) with those from the actual trajectory \
        scored over all eight vertices against half the parity. Cap at 241 after 240 steps. \
        Report sums of absolute errors by intervention at the larger drop and pooled \
        across the three modified starts at the smaller drop, counting all misses separately.",
    run: measurements,
};

fn measurements() -> Vec<Finding> {
    let sizes = [16384, 262144];
    let mut sums = [[0usize; 7]; 2];
    let mut missed = 0;
    for seed in 220001..=220064 {
        Sample::prefixes(seed, &sizes, |n, sample| {
            let row = &mut sums[sizes.binary_search(&n).unwrap()];
            for (j, [root, inverse]) in paired(sample, n).into_iter().enumerate() {
                for r in [root, inverse] {
                    let p = r.prediction;
                    missed += [r.observed, p.anchored, p.unanchored, p.training]
                        .into_iter()
                        .filter(|&t| t == CENSORED)
                        .count();
                }
                row[j] += root.observed.abs_diff(root.prediction.anchored);
                if j != 0 {
                    let p = inverse.prediction;
                    for (slot, t) in row[4..].iter_mut().zip([p.anchored, p.unanchored, p.training]) {
                        *slot += inverse.observed.abs_diff(t);
                    }
                }
            }
        });
    }
    let expected = [[128, 397, 63, 132, 119, 1381, 1424], [47, 221, 23, 49, 14, 1346, 1496]];
    let names = [
        "1/(8√n), zero",
        "1/(8√n), suppress",
        "1/(8√n), reinforce",
        "1/(8√n), cancel",
        "1/(8n), with shift",
        "1/(8n), without shift",
        "1/(8n), training loss",
    ];
    let mut out = vec![];
    for ((n, row), targets) in sizes.into_iter().zip(sums).zip(expected) {
        for ((name, value), target) in names.iter().zip(row).zip(targets) {
            out.push(Finding {
                name: format!("{n} examples, {name}, total absolute error"),
                value: value as f64,
                expected: Expected::Near {
                    value: target as f64,
                    within: 0.,
                },
            });
        }
    }
    out.push(Finding {
        name: "Missed crossings over both sizes, both levels and all times".into(),
        value: missed as f64,
        expected: Expected::AtMost(0.),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(x: &Model, y: &Model) -> f64 {
        x.iter()
            .zip(y)
            .map(|(l, r)| l.a * r.a + l.b * r.b + l.w.iter().zip(r.w).map(|(a, b)| a * b).sum::<f64>())
            .sum()
    }

    fn combine(mut x: Model, y: Model, scale: f64) -> Model {
        for (u, v) in x.iter_mut().zip(y) {
            u.a += scale * v.a;
            u.b += scale * v.b;
            for (s, z) in u.w.iter_mut().zip(v.w) {
                *s += scale * z;
            }
        }
        x
    }

    #[test]
    fn reduced_forecasts_match_full_directional_derivatives() {
        Sample::prefixes(13579, &[2048, 16384], |n, sample| {
            let mut model = start();
            for (u, h) in model.iter_mut().zip(force(&start(), sample)) {
                u.b = -8. * h.a;
            }
            let shift = combine(model, start(), -1.);
            let v = force(&model, sample);
            let h = 1e-5;
            // Directional derivative of the full negative gradient, including input weights.
            let apply = |x: Model| {
                let plus = force(&combine(model, x, h), sample);
                let minus = force(&combine(model, x, -h), sample);
                combine(Model::default(), combine(plus, minus, -1.), 0.5 / h)
            };
            let levels = [0.125 / n as f64, 0.125 / (n as f64).sqrt(), 0.003];
            let forecasts = expansion(&model, sample).predict(RATE, levels, 80);
            for (r, p) in levels.into_iter().zip(forecasts) {
                let mut z = Model::default();
                let mut times = [81; 3];
                for t in 1..=80 {
                    let next = combine(v, apply(z), 1.);
                    z = combine(z, next, RATE);
                    let response = apply(z);
                    let quad = dot(&z, &response) * 0.5;
                    for (slot, value) in times.iter_mut().zip([quad + dot(&shift, &response), quad, quad + dot(&v, &z)]) {
                        if *slot == 81 && value >= r {
                            *slot = t;
                        }
                    }
                    if !times.contains(&81) {
                        break;
                    }
                }
                assert_eq!(times, [p.anchored, p.unanchored, p.training]);
            }
        });
    }

    #[test]
    fn a_zero_force_never_forecasts_a_positive_drop() {
        let expansion = Expansion {
            force: vec![0.],
            gram: vec![1.],
            strength: vec![2.],
            offset: vec![1.],
        };
        let [p] = expansion.predict(1., [1e-12], 240);
        assert_eq!([241; 3], [p.anchored, p.unanchored, p.training]);
    }
}
