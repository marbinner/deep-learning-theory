//! The learner sees rotated examples only. Every checkpoint is chosen in
//! advance and scored on the complete input distribution after the update.
use dlt_experiments::learnability::{
    rotated::{D, Pair, Point, SIGNAL, dot, hidden_weights, trial},
    sample_count,
};

#[derive(Clone, Copy, Default)]
struct Unit {
    v: Point,
    a: f64,
    bias: f64,
}

#[derive(Clone, Copy)]
enum Act {
    Cubic,
    Relu,
    Biased,
}
impl Act {
    fn eval(self, z: f64) -> (f64, f64) {
        match self {
            Self::Cubic => (z * z * z, 3. * z * z),
            Self::Relu | Self::Biased => (z.max(0.), if z > 0. { 1. } else { 0. }),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Cubic => "cubic",
            Self::Relu => "relu",
            Self::Biased => "biased",
        }
    }
}

fn start(seed: u64, width: usize) -> Vec<Unit> {
    hidden_weights(seed, width).map(|v| Unit { v, a: 0., bias: 0. }).collect()
}
fn prediction(model: &[Unit], x: &Point, act: Act) -> f64 {
    let scale = 1. / (D as f64).sqrt();
    model.iter().map(|u| u.a * act.eval(dot(&u.v, x) * scale + u.bias).0).sum::<f64>() / (model.len() as f64).sqrt()
}
fn loss(model: &[Unit], data: &[Pair], act: Act) -> f64 {
    data.iter().map(|(x, y)| (prediction(model, x, act) - y).powi(2)).sum::<f64>() / (2. * data.len() as f64)
}

fn gradient(model: &[Unit], data: &[Pair], act: Act, grad: &mut [Unit], scratch: &mut [(f64, f64)]) -> f64 {
    grad.fill(Unit::default());
    let inv = 1. / (D as f64).sqrt();
    let norm = 1. / (model.len() as f64).sqrt();
    let mut total = 0.;
    for (x, y) in data {
        let mut sum = 0.;
        for (unit, tmp) in model.iter().zip(scratch.iter_mut()) {
            let (value, slope) = act.eval(dot(&unit.v, x) * inv + unit.bias);
            let a = unit.a * slope;
            sum += unit.a * value;
            // Every rotated vertex has squared length D.
            total += value * value + a * a;
            if matches!(act, Act::Biased) {
                total += a * a;
            }
            *tmp = (value, a * inv);
        }
        let scale = (sum * norm - y) * norm / data.len() as f64;
        for (g, &(value, slope)) in grad.iter_mut().zip(scratch.iter()) {
            g.a += scale * value;
            if matches!(act, Act::Biased) {
                g.bias += scale * slope / inv;
            }
            for (v, t) in g.v.iter_mut().zip(x) {
                *v += scale * slope * t;
            }
        }
    }
    total / (model.len() * data.len()) as f64
}

fn train(mut model: Vec<Unit>, data: &[Pair], act: Act, mut checkpoint: impl FnMut(usize, &[Unit], f64, usize)) {
    let mut next = model.clone();
    let mut grad = model.clone();
    let mut scratch = vec![(0., 0.); model.len()];
    let mut before = loss(&model, data, act);
    let mut backtracks = 0;
    for t in 1..=1024 {
        let rate = gradient(&model, data, act, &mut grad, &mut scratch);
        let mut eta = 0.5 / (1. + rate);
        loop {
            for ((u, g), out) in model.iter().zip(&grad).zip(&mut next) {
                out.a = u.a - eta * g.a;
                out.bias = u.bias - eta * g.bias;
                out.v = std::array::from_fn(|j| u.v[j] - eta * g.v[j]);
            }
            let after = loss(&next, data, act);
            if after <= before {
                before = after;
                std::mem::swap(&mut model, &mut next);
                break;
            }
            backtracks += 1;
            eta *= 0.5;
            assert!(eta > 1e-30, "failed to find a descent step");
        }
        if t == 128 || t == 1024 {
            checkpoint(t, &model, before, backtracks);
        }
    }
}

pub fn run(begin: u64, end: u64, follow: bool) {
    assert!(begin <= end);
    println!(
        "seed,multiple,n,basis,known_gain,third_gain,all_gain,activation,width,step,train_loss,population_gain,recovered,success,backtracks,degree,construction_error"
    );
    let (multiples, widths, acts): (&[f64], &[usize], &[Act]) = if follow {
        (&[4., 16.], &[64], &[Act::Cubic, Act::Relu, Act::Biased])
    } else {
        (&[0.5, 1., 2., 4.], &[8, 64], &[Act::Cubic, Act::Relu])
    };
    for seed in begin..=end {
        for &multiple in multiples {
            let n = sample_count(64, SIGNAL, multiple);
            let t = trial(seed, n);
            assert!(t.construction_error < 1e-8);
            for &width in widths {
                for &act in acts {
                    train(start(seed, width), &t.train, act, |step, model, train_loss, backtracks| {
                        let population_gain = SIGNAL.powi(2) / 2. - loss(model, &t.test, act);
                        let recovered = 2. * population_gain / SIGNAL.powi(2);
                        println!(
                            "{seed},{multiple},{n},{},{},{},{},{},{width},{step},{train_loss},{population_gain},{recovered},{},{backtracks},{},{}",
                            t.basis_found as u8,
                            t.known_gain,
                            t.third_gain,
                            t.all_gain,
                            act.name(),
                            (recovered > 0.5) as u8,
                            t.degree,
                            t.construction_error
                        );
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_layers_follow_the_derivative_of_the_empirical_loss() {
        let data = trial(8922, 18).train;
        let mut model = start(8922, 4);
        for (j, u) in model.iter_mut().enumerate() {
            u.a = j as f64 / 4. - 0.3;
        }
        for act in [Act::Cubic, Act::Relu, Act::Biased] {
            let mut grad = model.clone();
            gradient(&model, &data, act, &mut grad, &mut [(0., 0.); 4]);
            for j in 0..4 {
                for k in 0..=D + usize::from(matches!(act, Act::Biased)) {
                    let d = |h: f64| {
                        let mut m = model.clone();
                        if k == D + 1 {
                            m[j].bias += h;
                        } else if k == D {
                            m[j].a += h;
                        } else {
                            m[j].v[k] += h;
                        }
                        loss(&m, &data, act)
                    };
                    let approx = (d(1e-6) - d(-1e-6)) / 2e-6;
                    let exact = if k == D + 1 {
                        grad[j].bias
                    } else if k == D {
                        grad[j].a
                    } else {
                        grad[j].v[k]
                    };
                    assert!((exact - approx).abs() < 1e-6);
                }
            }
        }
    }
    #[test]
    fn zero_model_gets_zero_gain_and_no_test_inputs_enter_training() {
        let t = trial(8923, 40);
        let model = start(8923, 8);
        assert!((SIGNAL.powi(2) / 2. - loss(&model, &t.test, Act::Relu)).abs() < 1e-12);
        let mut seen = 0;
        train(model, &t.train, Act::Relu, |_, _, value, _| {
            assert!(value < 0.5);
            seen += 1
        });
        assert_eq!(seen, 2);
    }
}
