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
    pub predictions: [usize; 3],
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
    let mut predictions = [CENSORED; 3];
    let mut diagnostic = None;
    expansion.visit(RATE, CENSORED - 1, |t, z| {
        let scores = z.scores(RATE, cubic(&model, sample, &mixed, &z));
        for (slot, value) in predictions.iter_mut().zip(scores) {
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
