//! Full-batch gradient descent on a small tanh network: the sharpness of the training loss
//! along the way, for three learning rates, next to the threshold `2 / η` of each.

use std::cell::RefCell;

use crate::chart::{Axis, Chart, Column, Mark, Rule, Scale, Series};
use crate::rng::Rng;
use crate::{Args, Control, Figure, Kind};

pub static FIGURE: Figure = Figure {
    id: "edge-of-stability-sharpness",
    title: "Sharpness of a small tanh network under gradient descent at three learning rates",
    about: "A network with one hidden layer of 16 tanh units, one input and one output is trained to fit the \
            Chebyshev polynomial of degree four, 8*x*⁴ − 8*x*² + 1, at 12 equally spaced inputs from −1 to 1. \
            The training loss is half the mean squared error. The hidden weights and biases start as standard \
            normal draws, the output weights as normal draws with variance 1/16, and the output bias at zero. \
            The same start is trained three times by full-batch gradient descent, with the learning rates 0.125, \
            0.2 and 0.25, for 400 units of training time: the learning rate times the number of steps. Every 4 \
            units of time the sharpness is computed, which is the largest eigenvalue of the Hessian of the \
            training loss, by power iteration with exact products of the Hessian and a vector. The training \
            loss that is shown is the highest of each stretch of 4 units of time, so that a short rise is not \
            missed. This is a simulation of one small network, not the experiments of the paper.",
    file: file!(),
    controls: &[Control {
        name: "shown",
        label: "Shown",
        kind: Kind::Steps(&[("Sharpness", 0.0), ("Training loss", 1.0)]),
        default: 0.0,
    }],
    sampled: true,
    build: crate::Build::Code(build),
};

/// The number of hidden units.
const HIDDEN: usize = 16;

/// The learning rates of the three runs. The threshold of the first, 16, lies above any
/// sharpness that the network reaches: it is the run to compare the others with.
pub const RATES: [f64; 3] = [0.125, 0.2, 0.25];

/// How long a run is, in units of training time, and how often it is measured.
const HORIZON: f64 = 400.0;
const EVERY: f64 = 4.0;

// Once the sharpness is at the threshold the run is sensitive to the last digit of every
// number in it. The exponential and the logarithm of the standard library are not the same
// to the last digit on every machine, and the page is built on one machine and drawn again in
// the reader's browser. So the three functions below use additions, multiplications and
// divisions alone, which are.

/// The powers `2^(j/32)` for `j` from 0 to 31.
#[rustfmt::skip]
const ROOTS: [f64; 32] = [
    1.0, 1.0218971486541166, 1.0442737824274138, 1.0671404006768237,
    1.0905077326652577, 1.1143867425958924, 1.1387886347566916, 1.1637248587775775,
    1.189207115002721, 1.215247359980469, 1.241857812073484, 1.2690509571917332,
    1.2968395546510096, 1.3252366431597413, 1.3542555469368927, 1.383909881963832,
    std::f64::consts::SQRT_2, 1.4451808069770467, 1.4768261459394993, 1.5091644275934228,
    1.5422108254079407, 1.5759808451078865, 1.6104903319492543, 1.645755478153965,
    1.681792830507429, 1.718619298122478, 1.7562521603732995, 1.7947090750031072,
    1.8340080864093424, 1.8741676341103, 1.9152065613971474, 1.9571441241754002,
];

/// The exponential function, to about fifteen digits: `x = (32 q + j) ln 2 / 32 + r` with a
/// small `r`, so that `exp(x) = 2^q 2^(j/32) exp(r)`, and `exp(r)` by its Taylor polynomial.
fn exp(x: f64) -> f64 {
    if x > 700.0 {
        return f64::INFINITY;
    }
    if x < -700.0 {
        return 0.0;
    }
    // The logarithm of two in two parts, the first with few digits, so that its multiples
    // are exact.
    const HIGH: f64 = 6.931_471_803_691_238e-1 / 32.0;
    const LOW: f64 = 1.908_214_929_270_587_7e-10 / 32.0;
    let k = (x * (32.0 * std::f64::consts::LOG2_E)).round();
    let r = (x - k * HIGH) - k * LOW;
    let taylor = 1.0 + r * (1.0 + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0))))));
    let k = k as i64;
    let (q, j) = (k.div_euclid(32), k.rem_euclid(32));
    ROOTS[j as usize] * taylor * f64::from_bits(((1023 + q) as u64) << 52)
}

/// The hyperbolic tangent, `1 - 2 / (exp(2a) + 1)`.
fn tanh(a: f64) -> f64 {
    1.0 - 2.0 / (exp(2.0 * a) + 1.0)
}

/// The natural logarithm of a positive number that is not subnormal: `x = m 2^e` with `m`
/// between `√½` and `√2`, and `ln m = 2 artanh((m - 1) / (m + 1))` by its series.
fn ln(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut e = ((bits >> 52) & 0x7ff) as i64 - 1023;
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > std::f64::consts::SQRT_2 {
        m *= 0.5;
        e += 1;
    }
    let z = (m - 1.0) / (m + 1.0);
    let square = z * z;
    let mut sum = 0.0;
    for n in (0..=11).rev() {
        sum = sum * square + 1.0 / f64::from(2 * n + 1);
    }
    e as f64 * std::f64::consts::LN_2 + 2.0 * z * sum
}

/// A standard normal variable by the polar method of Marsaglia, with the logarithm above.
fn normal(rng: &mut Rng) -> f64 {
    loop {
        let (u, v) = (2.0 * rng.uniform() - 1.0, 2.0 * rng.uniform() - 1.0);
        let s = u * u + v * v;
        if s > 0.0 && s < 1.0 {
            return u * (-2.0 * ln(s) / s).sqrt();
        }
    }
}

/// The network `f(x) = Σ v_j tanh(w_j x + b_j) + c` on scalar inputs, with its parameters in
/// one vector: the `w_j`, then the `b_j`, then the `v_j`, then `c`.
pub struct Task {
    pub hidden: usize,
    pub inputs: Vec<f64>,
    pub targets: Vec<f64>,
}

impl Task {
    /// Half the mean squared error, and its gradient written into `gradient`.
    pub fn loss(&self, theta: &[f64], gradient: &mut [f64]) -> f64 {
        let h = self.hidden;
        let (w, rest) = theta.split_at(h);
        let (b, rest) = rest.split_at(h);
        let (v, c) = rest.split_at(h);
        gradient.fill(0.0);
        let mut total = 0.0;
        let mut units = vec![0.0; h];
        for (&x, &y) in self.inputs.iter().zip(&self.targets) {
            let mut output = c[0];
            for j in 0..h {
                units[j] = tanh(w[j] * x + b[j]);
                output += v[j] * units[j];
            }
            let residual = output - y;
            total += 0.5 * residual * residual;
            for j in 0..h {
                let t = units[j];
                let slope = residual * v[j] * (1.0 - t * t);
                gradient[j] += slope * x;
                gradient[h + j] += slope;
                gradient[2 * h + j] += residual * t;
            }
            gradient[3 * h] += residual;
        }
        let n = self.inputs.len() as f64;
        for entry in gradient.iter_mut() {
            *entry /= n;
        }
        total / n
    }

    /// The product of the Hessian of the loss at `theta` with `direction`, exactly: the
    /// derivative of the gradient along the direction.
    pub fn hessian_times(&self, theta: &[f64], direction: &[f64], out: &mut [f64]) {
        let h = self.hidden;
        let (w, rest) = theta.split_at(h);
        let (b, rest) = rest.split_at(h);
        let (v, c) = rest.split_at(h);
        let (dw, rest) = direction.split_at(h);
        let (db, rest) = rest.split_at(h);
        let (dv, dc) = rest.split_at(h);
        out.fill(0.0);
        let mut units = vec![0.0; h];
        for (&x, &y) in self.inputs.iter().zip(&self.targets) {
            let mut output = c[0];
            // The derivative of the output along the direction.
            let mut moved = dc[0];
            for j in 0..h {
                let t = tanh(w[j] * x + b[j]);
                units[j] = t;
                output += v[j] * t;
                moved += dv[j] * t + v[j] * (1.0 - t * t) * (dw[j] * x + db[j]);
            }
            let residual = output - y;
            for j in 0..h {
                let t = units[j];
                let s = 1.0 - t * t;
                let da = dw[j] * x + db[j];
                // The derivative of `residual v_j s` along the direction.
                let slope = moved * v[j] * s + residual * dv[j] * s - 2.0 * residual * v[j] * t * s * da;
                out[j] += slope * x;
                out[h + j] += slope;
                out[2 * h + j] += moved * t + residual * s * da;
            }
            out[3 * h] += moved;
        }
        let n = self.inputs.len() as f64;
        for entry in out.iter_mut() {
            *entry /= n;
        }
    }

    /// The eigenvalue of the Hessian at `theta` that is largest in absolute value, by power
    /// iteration from `vector`, which is left at the eigenvector.
    pub fn sharpness(&self, theta: &[f64], vector: &mut [f64], rounds: usize) -> f64 {
        let mut image = vec![0.0; vector.len()];
        let mut value = 0.0;
        for _ in 0..rounds {
            self.hessian_times(theta, vector, &mut image);
            value = vector.iter().zip(&image).map(|(a, b)| a * b).sum();
            let length = image.iter().map(|a| a * a).sum::<f64>().sqrt();
            if length == 0.0 {
                break;
            }
            for (entry, a) in vector.iter_mut().zip(&image) {
                *entry = a / length;
            }
        }
        value
    }
}

/// The task of the figure: the Chebyshev polynomial of degree four at 12 equally spaced inputs
/// from -1 to 1, for a network with `HIDDEN` units. With it, the parameters that training
/// starts from: standard normal hidden weights and biases, output weights with variance
/// `1 / HIDDEN`, and an output bias of zero.
pub fn start(seed: u64) -> (Task, Vec<f64>) {
    let inputs: Vec<f64> = (0..12).map(|i| -1.0 + 2.0 * f64::from(i) / 11.0).collect();
    let targets = inputs.iter().map(|&x| 8.0 * (x * x) * (x * x) - 8.0 * (x * x) + 1.0).collect();
    let mut rng = Rng::new(seed);
    let mut theta = vec![0.0; 3 * HIDDEN + 1];
    for entry in &mut theta[..2 * HIDDEN] {
        *entry = normal(&mut rng);
    }
    for entry in &mut theta[2 * HIDDEN..3 * HIDDEN] {
        *entry = normal(&mut rng) / (HIDDEN as f64).sqrt();
    }
    let task = Task {
        hidden: HIDDEN,
        inputs,
        targets,
    };
    (task, theta)
}

/// What is kept of a run at one of the times at which it is measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    /// The training time: the learning rate times the number of steps so far.
    pub time: f64,
    pub sharpness: f64,
    /// The highest training loss since the time before, or the loss at the start.
    pub loss: f64,
}

/// Gradient descent with the given learning rate from `theta`, measured every `EVERY` units
/// of training time up to `HORIZON`. A run whose loss stops being a number ends there.
pub fn run(task: &Task, theta: &[f64], rate: f64) -> Vec<Measured> {
    let mut theta = theta.to_vec();
    let mut gradient = vec![0.0; theta.len()];
    // Any vector that is not at a right angle to the top eigenvector will do to start from.
    let mut vector: Vec<f64> = (0..theta.len()).map(|i| ((i * 7 + 3) % 11) as f64 - 5.0).collect();
    let between = (EVERY / rate).round() as usize;
    let mut measured = Vec::new();
    let mut highest = 0.0_f64;
    for step in 0..=(HORIZON / rate).round() as usize {
        let loss = task.loss(&theta, &mut gradient);
        if !loss.is_finite() {
            break;
        }
        highest = highest.max(loss);
        if step % between == 0 {
            measured.push(Measured {
                time: step as f64 * rate,
                sharpness: task.sharpness(&theta, &mut vector, if step == 0 { 60 } else { 3 }),
                loss: highest,
            });
            highest = 0.0;
        }
        for (parameter, slope) in theta.iter_mut().zip(&gradient) {
            *parameter -= rate * slope;
        }
    }
    measured
}

/// The three runs for a seed.
struct Runs {
    seed: u64,
    runs: Vec<Vec<Measured>>,
}

thread_local! {
    /// The last runs, which stay the same while the reader changes what is shown.
    static LAST: RefCell<Option<Runs>> = const { RefCell::new(None) };
}

fn build(args: &Args) -> Chart {
    let loss = args.values[0] == 1.0;
    LAST.with_borrow_mut(|last| {
        if !matches!(last, Some(runs) if runs.seed == args.seed) {
            let (task, theta) = start(args.seed);
            *last = Some(Runs {
                seed: args.seed,
                runs: RATES.iter().map(|&rate| run(&task, &theta, rate)).collect(),
            });
        }
        let runs = &last.as_ref().expect("the runs were just made").runs;
        let value = |measured: &Measured| if loss { measured.loss } else { measured.sharpness };
        // The readout and the table: every tenth measurement, which is every 40 units of time.
        let shown: Vec<usize> = (0..=(HORIZON / EVERY) as usize).step_by(10).collect();
        let names = [
            "Learning rate 0.125, whose threshold of 16 is out of reach",
            "Learning rate 0.2, with the threshold 2/0.2 = 10",
            "Learning rate 0.25, with the threshold 2/0.25 = 8",
        ];
        // The mean sharpness of a run over the last quarter of the time.
        let late = |run: &[Measured]| -> f64 {
            let tail: Vec<f64> = run.iter().filter(|m| m.time >= 0.75 * HORIZON).map(|m| m.sharpness).collect();
            tail.iter().sum::<f64>() / tail.len().max(1) as f64
        };

        Chart {
            x: Axis {
                title: "Training time: the learning rate times the number of steps".to_string(),
                min: 0.0,
                max: HORIZON,
                scale: Scale::Linear,
                ticks: (0..=8).map(|k| 50.0 * f64::from(k)).collect(),
            },
            y: if loss {
                Axis {
                    title: "Training loss (logarithmic scale)".to_string(),
                    min: 0.003,
                    max: 10.0,
                    scale: Scale::Log,
                    ticks: vec![0.01, 0.1, 1.0, 10.0],
                }
            } else {
                Axis {
                    title: "Sharpness: the largest eigenvalue of the Hessian of the training loss".to_string(),
                    min: 4.0,
                    max: 14.0,
                    scale: Scale::Linear,
                    ticks: (2..=7).map(|k| 2.0 * f64::from(k)).collect(),
                }
            },
            lead: vec!["Training time".to_string()],
            columns: shown
                .iter()
                .map(|&k| Column {
                    x: EVERY * k as f64,
                    cells: vec![format!("{}", EVERY * k as f64)],
                })
                .collect(),
            series: runs
                .iter()
                .zip(names)
                .enumerate()
                .map(|(slot, (run, name))| Series {
                    name: name.to_string(),
                    slot: slot as u8,
                    mark: Mark::Line,
                    curve: run.iter().map(|measured| (measured.time, value(measured))).collect(),
                    base: Vec::new(),
                    values: shown.iter().map(|&k| run.get(k).map(value)).collect(),
                    label: None,
                })
                .collect(),
            rules: if loss {
                Vec::new()
            } else {
                vec![
                    Rule {
                        at: 10.0,
                        vertical: false,
                        label: "2/*η* = 10".to_string(),
                    },
                    Rule {
                        at: 8.0,
                        vertical: false,
                        label: "2/*η* = 8".to_string(),
                    },
                ]
            },
            alt: format!(
                "The sharpness of the training loss against training time for three learning rates, from the same start at a sharpness of {:.1}. Over the last quarter of the time the mean sharpness is {:.1} for the learning rate 0.125, {:.1} for 0.2, whose threshold is 10, and {:.1} for 0.25, whose threshold is 8. The highest training loss after the first 100 units of time is {:.3}, {:.3} and {:.3}.",
                runs[0][0].sharpness,
                late(&runs[0]),
                late(&runs[1]),
                late(&runs[2]),
                highest(&runs[0]),
                highest(&runs[1]),
                highest(&runs[2]),
            ),
        }
    })
}

/// The highest training loss of a run after the first 100 units of time.
fn highest(run: &[Measured]) -> f64 {
    run.iter().filter(|m| m.time > 100.0).map(|m| m.loss).fold(0.0, f64::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exponential_the_tangent_and_the_logarithm_agree_with_the_standard_library() {
        for k in -4000..=4000 {
            let x = 0.01 * f64::from(k) + 0.001_234;
            assert!((exp(x) / x.exp() - 1.0).abs() < 4e-15, "exp({x}) = {}", exp(x));
            assert!((tanh(x) - x.tanh()).abs() < 4e-15, "tanh({x}) = {}", tanh(x));
        }
        assert_eq!((exp(0.0), exp(800.0), exp(-800.0)), (1.0, f64::INFINITY, 0.0));
        assert_eq!((tanh(0.0), tanh(500.0), tanh(-500.0)), (0.0, 1.0, -1.0));
        for k in 1..=4000 {
            let x = f64::from(k) / 4000.0 * f64::from(k % 7 + 1) * 1e-3_f64.powi(k % 5);
            assert!((ln(x) - x.ln()).abs() < 4e-15 * (1.0 + x.ln().abs()), "ln({x}) = {}", ln(x));
        }
    }

    #[test]
    fn the_normal_variables_of_this_figure_have_mean_zero_and_variance_one() {
        let mut rng = Rng::new(4);
        let draws: Vec<f64> = (0..200_000).map(|_| normal(&mut rng)).collect();
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        let variance = draws.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / draws.len() as f64;
        let fourth = draws.iter().map(|v| (v - mean).powi(4)).sum::<f64>() / draws.len() as f64;
        assert!(
            mean.abs() < 0.01 && (variance - 1.0).abs() < 0.01 && (fourth - 3.0).abs() < 0.1,
            "{mean} {variance} {fourth}"
        );
    }

    /// A direction to try the derivatives along.
    fn direction(length: usize, shift: usize) -> Vec<f64> {
        (0..length).map(|i| (((i + shift) * 37 % 17) as f64 - 8.0) / 8.0).collect()
    }

    #[test]
    fn the_gradient_and_the_hessian_product_are_the_derivatives_of_the_loss() {
        let (task, theta) = start(3);
        let p = theta.len();
        let mut gradient = vec![0.0; p];
        let mut scratch = vec![0.0; p];
        task.loss(&theta, &mut gradient);
        let along = direction(p, 1);
        let moved = |by: f64| -> Vec<f64> { theta.iter().zip(&along).map(|(t, d)| t + by * d).collect() };
        // The loss along the direction, by a central difference.
        let step = 1e-5;
        let slope = (task.loss(&moved(step), &mut scratch) - task.loss(&moved(-step), &mut scratch)) / (2.0 * step);
        let expected: f64 = gradient.iter().zip(&along).map(|(g, d)| g * d).sum();
        assert!(
            (slope - expected).abs() < 1e-7 * (1.0 + expected.abs()),
            "{slope} against {expected}"
        );
        // The gradient along the direction, by a central difference.
        let (mut ahead, mut behind, mut product) = (vec![0.0; p], vec![0.0; p], vec![0.0; p]);
        task.loss(&moved(step), &mut ahead);
        task.loss(&moved(-step), &mut behind);
        task.hessian_times(&theta, &along, &mut product);
        for i in 0..p {
            let difference = (ahead[i] - behind[i]) / (2.0 * step);
            assert!(
                (difference - product[i]).abs() < 1e-6 * (1.0 + product[i].abs()),
                "entry {i}: {difference} against {}",
                product[i]
            );
        }
    }

    /// The largest eigenvalue of the Hessian, slowly and surely: power iteration on the
    /// Hessian plus a multiple of the identity that makes every eigenvalue positive.
    fn largest_eigenvalue(task: &Task, theta: &[f64]) -> f64 {
        let p = theta.len();
        let shift = 100.0;
        let mut vector = direction(p, 5);
        let mut image = vec![0.0; p];
        let mut value = 0.0;
        for _ in 0..4000 {
            task.hessian_times(theta, &vector, &mut image);
            for (entry, v) in image.iter_mut().zip(&vector) {
                *entry += shift * v;
            }
            let length = image.iter().map(|a| a * a).sum::<f64>().sqrt();
            value = vector.iter().zip(&image).map(|(a, b)| a * b).sum::<f64>() / vector.iter().map(|a| a * a).sum::<f64>();
            for (entry, a) in vector.iter_mut().zip(&image) {
                *entry = a / length;
            }
        }
        value - shift
    }

    #[test]
    fn the_sharpness_that_is_measured_is_the_largest_eigenvalue_of_the_hessian() {
        let (task, start) = start(2);
        let mut theta = start.clone();
        let mut gradient = vec![0.0; theta.len()];
        let mut vector: Vec<f64> = (0..theta.len()).map(|i| ((i * 7 + 3) % 11) as f64 - 5.0).collect();
        let rate = 0.2;
        let between = (EVERY / rate).round() as usize;
        for step in 0..=1800_usize {
            task.loss(&theta, &mut gradient);
            if step % between == 0 {
                // The same sequence of measurements as in a run, so the same warm starts.
                let quick = task.sharpness(&theta, &mut vector, if step == 0 { 60 } else { 3 });
                if step % 300 == 0 {
                    let sure = largest_eigenvalue(&task, &theta);
                    assert!((quick / sure - 1.0).abs() < 0.02, "step {step}: {quick} against {sure}");
                }
            }
            for (parameter, slope) in theta.iter_mut().zip(&gradient) {
                *parameter -= rate * slope;
            }
        }
    }

    /// What the paper reports, in this small network: below the threshold the sharpness rises;
    /// at the threshold it stays; and from then on the loss no longer falls at every step.
    #[test]
    fn the_sharpness_rises_to_the_threshold_and_stays_there() {
        let late = |run: &[Measured]| -> f64 {
            let tail: Vec<f64> = run.iter().filter(|m| m.time >= 0.75 * HORIZON).map(|m| m.sharpness).collect();
            tail.iter().sum::<f64>() / tail.len() as f64
        };
        for seed in 0..6 {
            let (task, theta) = start(seed);
            let runs: Vec<Vec<Measured>> = RATES.iter().map(|&rate| run(&task, &theta, rate)).collect();
            assert!(runs.iter().all(|run| run.len() == 101), "seed {seed}: a run ended early");
            let first = runs[0][0].sharpness;
            let top = runs[0].iter().map(|m| m.sharpness).fold(0.0, f64::max);
            // The run to compare with: below its threshold of 16, and sharpening.
            assert!(top < 14.5 && late(&runs[0]) > first + 1.5, "seed {seed}: from {first} to {top}");
            assert!(runs[0].windows(2).skip(1).all(|pair| pair[1].loss < pair[0].loss), "seed {seed}");
            for (run, rate) in runs.iter().zip(RATES).skip(1) {
                let threshold = 2.0 / rate;
                if top < threshold + 0.5 {
                    // This start never comes near the threshold: nothing to see at this rate.
                    continue;
                }
                assert!(
                    (late(run) / threshold - 1.0).abs() < 0.05,
                    "seed {seed}, rate {rate}: {}",
                    late(run)
                );
                assert!(
                    run.windows(2).skip(1).any(|pair| pair[1].loss > pair[0].loss),
                    "seed {seed}, rate {rate}"
                );
            }
        }
    }

    #[test]
    fn the_run_changes_with_the_seed_and_only_with_it() {
        let quick = |seed: u64| {
            let (task, theta) = start(seed);
            run(&task, &theta, 0.25)
        };
        assert_eq!(quick(1), quick(1));
        assert_ne!(quick(1), quick(2));
    }
}
