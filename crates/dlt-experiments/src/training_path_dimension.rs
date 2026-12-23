//! How many dimensions the path of training needs, and the bound from the complex times that it
//! extends to.

use std::f64::consts::{FRAC_PI_2, PI};
use std::ops::{Add, Mul, Sub};
use std::thread;

use dlt_figures::rng::Rng;

use crate::predictive_numbers::{eigen, rates, weights};
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "dimension-of-a-training-path",
    title: "The dimension of the path of training and its bound from complex times",
    method: "A network *f*(*x*) = (1/*m*) Σⱼ *a*ⱼ tanh(*w*ⱼ·*x*) is trained in all weights by *m* times the negative \
             gradient of the squared loss on 32 examples up to the time 400. The 8-dimensional inputs have length one. \
             The labels are those of a network with three units, scaled to the mean square one, or random signs. At the \
             start the *w*ⱼ are uniform on the unit sphere and the *a*ⱼ are ±1. Distances are in the Euclidean norm \
             divided by √*m*. The path is computed by the method of Runge and Kutta, for the ReLU with \
             shorter steps, at 121 times that are evenly spaced in *s* = log(1 + *t*). The number of leading principal components that span a subspace from which none of \
             these points is farther away than the accuracy is an upper bound on its dimension. The dimension that it needs at least is the \
             number that keeps the mean square distance within the accuracy. The accuracy is relative to the \
             largest distance of the path from its start. For the bound the same equations are solved in complex time \
             along the lines on which the imaginary part of *s* is 0.175, 0.35, 0.525 and 0.7, and from three points of \
             each line back to real times. There the solution has to agree with the path. A singularity between the \
             lines and the real times would make it differ. This is numerical evidence, not a proof, that the path \
             extends to all times whose *s* has a distance below 0.7 from the interval. The largest distance of the path from its \
             middle on these lines is the number *M* of the theorem. The last findings rebuild the path from 14 of its \
             points with the times and the weights of the proof.",
    file: file!(),
    run,
};

const EXAMPLES: usize = 32;
const INPUTS: usize = 8;
const TIME: f64 = 400.0;
const SAMPLES: usize = 121;
/// The distance in the logarithmic time to which the path is extended.
const ANGLE: f64 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Complex {
    re: f64,
    im: f64,
}

/// The numbers that the equations of training are solved with, real or complex.
trait Number: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> {
    fn real(value: f64) -> Self;
    fn scale(self, factor: f64) -> Self;
    fn tanh(self) -> Self;
    fn square(self) -> f64;
    fn imaginary(self) -> f64;
    fn positive(self) -> bool;
}

impl Number for f64 {
    fn real(value: f64) -> f64 {
        value
    }
    fn scale(self, factor: f64) -> f64 {
        self * factor
    }
    fn tanh(self) -> f64 {
        self.tanh()
    }
    fn square(self) -> f64 {
        self * self
    }
    fn imaginary(self) -> f64 {
        0.0
    }
    fn positive(self) -> bool {
        self > 0.0
    }
}

impl Add for Complex {
    type Output = Complex;
    fn add(self, other: Complex) -> Complex {
        Complex {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }
}

impl Sub for Complex {
    type Output = Complex;
    fn sub(self, other: Complex) -> Complex {
        Complex {
            re: self.re - other.re,
            im: self.im - other.im,
        }
    }
}

impl Mul for Complex {
    type Output = Complex;
    fn mul(self, other: Complex) -> Complex {
        Complex {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }
}

impl Number for Complex {
    fn real(value: f64) -> Complex {
        Complex { re: value, im: 0.0 }
    }
    fn scale(self, factor: f64) -> Complex {
        Complex {
            re: self.re * factor,
            im: self.im * factor,
        }
    }
    /// tanh(*x* + i*y*) = (tanh *x* + i tan *y*) / (1 + i tanh *x* tan *y*).
    fn tanh(self) -> Complex {
        let (x, y) = (self.re.tanh(), self.im.tan());
        let size = 1.0 + x * x * y * y;
        Complex {
            re: x * (1.0 + y * y) / size,
            im: y * (1.0 - x * x) / size,
        }
    }
    fn square(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    fn imaginary(self) -> f64 {
        self.im
    }
    fn positive(self) -> bool {
        self.re > 0.0
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Activation {
    Tanh,
    Relu,
}

struct Task {
    inputs: Vec<[f64; INPUTS]>,
    labels: Vec<f64>,
}

fn direction(rng: &mut Rng) -> [f64; INPUTS] {
    let mut x = [0.0; INPUTS];
    x.iter_mut().for_each(|x| *x = rng.normal());
    let size = x.iter().map(|x| x * x).sum::<f64>().sqrt();
    x.map(|x| x / size)
}

impl Task {
    fn new(random: bool) -> Task {
        let mut rng = Rng::new(11);
        let inputs: Vec<_> = (0..EXAMPLES).map(|_| direction(&mut rng)).collect();
        let teacher: Vec<_> = (0..3).map(|_| direction(&mut rng)).collect();
        let mut labels: Vec<f64> = inputs
            .iter()
            .map(|x| {
                let units = teacher.iter().zip([1.0, -1.0, 0.7]);
                units
                    .map(|(w, a)| a * (2.0 * w.iter().zip(x).map(|(w, x)| w * x).sum::<f64>()).tanh())
                    .sum()
            })
            .collect();
        if random {
            labels.iter_mut().for_each(|y| *y = if rng.uniform() < 0.5 { -1.0 } else { 1.0 });
        }
        let size = (labels.iter().map(|y| y * y).sum::<f64>() / EXAMPLES as f64).sqrt();
        labels.iter_mut().for_each(|y| *y /= size);
        Task { inputs, labels }
    }
}

/// The weights of the units one after the other, the input weights of a unit before its output weight.
type State<N> = Vec<N>;

fn start(width: usize) -> State<f64> {
    let mut rng = Rng::new(29);
    (0..width)
        .flat_map(|_| {
            let w = direction(&mut rng);
            let a = if rng.uniform() < 0.5 { -1.0 } else { 1.0 };
            w.into_iter().chain([a])
        })
        .collect()
}

/// The velocity, and the largest imaginary part of the input of a unit.
fn velocity<N: Number>(task: &Task, activation: Activation, state: &[N]) -> (State<N>, f64) {
    let width = state.len() / (INPUTS + 1);
    let zero = N::real(0.0);
    let mut errors: Vec<N> = task.labels.iter().map(|y| N::real(-y)).collect();
    let mut values = vec![(zero, zero); width * EXAMPLES];
    let mut widest = 0f64;
    for (unit, values) in state.chunks_exact(INPUTS + 1).zip(values.chunks_exact_mut(EXAMPLES)) {
        for ((x, value), error) in task.inputs.iter().zip(values).zip(&mut errors) {
            let z = unit.iter().zip(x).fold(zero, |sum, (w, &x)| sum + w.scale(x));
            widest = widest.max(z.imaginary().abs());
            *value = match activation {
                Activation::Tanh => {
                    let h = z.tanh();
                    (h, N::real(1.0) - h * h)
                }
                Activation::Relu if z.positive() => (z, N::real(1.0)),
                Activation::Relu => (zero, zero),
            };
            *error = *error + (unit[INPUTS] * value.0).scale(1.0 / width as f64);
        }
    }
    let rate = -1.0 / EXAMPLES as f64;
    let mut speed = vec![zero; state.len()];
    for ((unit, values), speed) in state
        .chunks_exact(INPUTS + 1)
        .zip(values.chunks_exact(EXAMPLES))
        .zip(speed.chunks_exact_mut(INPUTS + 1))
    {
        for ((x, value), &error) in task.inputs.iter().zip(values).zip(&errors) {
            let error = error.scale(rate);
            let back = error * unit[INPUTS] * value.1;
            for (speed, &x) in speed.iter_mut().zip(x) {
                *speed = *speed + back.scale(x);
            }
            speed[INPUTS] = speed[INPUTS] + error * value.0;
        }
    }
    (speed, widest)
}

/// One step of the method of Runge and Kutta. Gives the largest imaginary part of an input before the step.
fn step<N: Number>(task: &Task, activation: Activation, state: &mut State<N>, time: N) -> f64 {
    let ahead = |speed: &[N], factor: f64| -> State<N> { state.iter().zip(speed).map(|(&w, &v)| w + (v * time).scale(factor)).collect() };
    let (k1, widest) = velocity(task, activation, state);
    let (k2, _) = velocity(task, activation, &ahead(&k1, 0.5));
    let (k3, _) = velocity(task, activation, &ahead(&k2, 0.5));
    let (k4, _) = velocity(task, activation, &ahead(&k3, 1.0));
    for (i, w) in state.iter_mut().enumerate() {
        *w = *w + ((k1[i] + (k2[i] + k3[i]).scale(2.0) + k4[i]) * time).scale(1.0 / 6.0);
    }
    widest
}

/// The path at the given times, which do not decrease.
fn path(task: &Task, activation: Activation, width: usize, times: &[f64]) -> Vec<State<f64>> {
    let mut state = start(width);
    let mut now = 0.0;
    times
        .iter()
        .map(|&time| {
            // The velocity of the ReLU network jumps, so its path needs shorter steps.
            let longest = match activation {
                Activation::Tanh => 0.5,
                Activation::Relu => 0.125,
            };
            let steps = ((time - now) / (0.2 * longest * (1.0 + now)).min(longest)).ceil().max(1.0);
            for _ in 0..steps as usize {
                step(task, activation, &mut state, (time - now) / steps);
            }
            now = time;
            state.clone()
        })
        .collect()
}

fn distance<N: Number>(a: &[N], b: &[f64]) -> f64 {
    let width = b.len() / (INPUTS + 1);
    (a.iter().zip(b).map(|(&a, &b)| (a - N::real(b)).square()).sum::<f64>() / width as f64).sqrt()
}

fn times(last: f64) -> Vec<f64> {
    let length = (1.0 + last).ln();
    (0..SAMPLES).map(|i| (length * i as f64 / (SAMPLES - 1) as f64).exp_m1()).collect()
}

fn extent(points: &[State<f64>]) -> f64 {
    points.iter().map(|point| distance(point, &points[0])).fold(0.0, f64::max)
}

/// For each accuracy, relative to the extent, a number of dimensions that is enough for the points
/// and one that is needed: the number of principal components that keep every point within the
/// accuracy, and the least number that keeps the mean square distance within it.
fn dimensions(points: &[State<f64>], accuracies: &[f64]) -> Vec<(usize, usize)> {
    let (count, size) = (points.len(), points[0].len());
    let width = size / (INPUTS + 1);
    let extent = extent(points);
    let mean: Vec<f64> = (0..size).map(|i| points.iter().map(|p| p[i]).sum::<f64>() / count as f64).collect();
    let centred: Vec<Vec<f64>> = points.iter().map(|p| p.iter().zip(&mean).map(|(p, m)| p - m).collect()).collect();
    let products: Vec<Vec<f64>> = centred
        .iter()
        .map(|p| {
            centred
                .iter()
                .map(|q| p.iter().zip(q).map(|(p, q)| p * q).sum::<f64>() / width as f64)
                .collect()
        })
        .collect();
    let (values, vectors) = eigen(products);
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|&i, &j| values[i].total_cmp(&values[j]));
    accuracies
        .iter()
        .map(|accuracy| {
            // The square distances that are left, from the smallest component on.
            let mut rest = vec![0f64; count];
            let (mut enough, mut needed) = (count, count);
            for &k in &order {
                for (rest, x) in rest.iter_mut().zip(&vectors[k]) {
                    *rest += x * x * values[k].max(0.0);
                }
                let limit = (accuracy * extent).powi(2);
                if rest.iter().fold(0.0, |a: f64, &b| a.max(b)) <= limit {
                    enough -= 1;
                }
                if rest.iter().sum::<f64>() / count as f64 <= limit {
                    needed -= 1;
                } else {
                    break;
                }
            }
            (enough, needed)
        })
        .collect()
}

/// The largest imaginary part of an input of a unit and the largest distance from `middle`, on the
/// line on which the logarithmic time has the given imaginary part, up to the end of the region.
fn line(task: &Task, width: usize, angle: f64, middle: &[f64]) -> (f64, f64, f64) {
    let origin: State<Complex> = start(width).into_iter().map(Complex::real).collect();
    let at = |size: f64, angle: f64| Complex {
        re: size * angle.cos() - 1.0,
        im: size * angle.sin(),
    };
    let (mut widest, mut farthest) = (0f64, 0f64);
    let mut go = |state: &mut State<Complex>, now: &mut Complex, to: Complex| {
        let way = to - *now;
        let steps = (way.square().sqrt() / (0.1 * (1.0 + now.square().sqrt())).min(0.5)).ceil().max(1.0);
        for _ in 0..steps as usize {
            widest = widest.max(step(task, Activation::Tanh, state, way.scale(1.0 / steps)));
            farthest = farthest.max(distance(state, middle));
        }
        *now = to;
    };
    let (mut state, mut now) = (origin, Complex::real(0.0));
    for i in 1..=8 {
        go(&mut state, &mut now, at(1.0, angle * f64::from(i) / 8.0));
    }
    let (corner, time) = (state.clone(), now);
    go(&mut state, &mut now, at((-ANGLE).exp(), angle));
    (state, now) = (corner, time);
    let length = (1.0 + TIME).ln() + ANGLE;
    let mut returned = Vec::new();
    for i in 1..=60 {
        let size = (length * f64::from(i) / 60.0).exp();
        go(&mut state, &mut now, at(size, angle));
        // From three points of the line go back to real times.
        if [15, 35, 53].contains(&i) {
            let (mut back, mut time) = (state.clone(), now);
            for part in (0..16).rev() {
                go(&mut back, &mut time, at(size, angle * f64::from(part) / 16.0));
            }
            returned.push((time.re, back));
        }
    }
    let real: Vec<f64> = [0.0].into_iter().chain(returned.iter().map(|r| r.0)).collect();
    let real = path(task, Activation::Tanh, width, &real);
    let gap = returned
        .iter()
        .zip(&real[1..])
        .map(|((_, back), real)| distance(back, real))
        .fold(0.0, f64::max);
    (widest, farthest, gap)
}

/// The path in the coordinate *Y* of the proof, in which the region is the right half plane.
struct Chart {
    end: f64,
}

impl Chart {
    const Q: f64 = 0.207_879_576_350_761_9;

    fn new(last: f64) -> Chart {
        Chart {
            end: (PI * (1.0 + last).ln() / (2.0 * ANGLE)).exp(),
        }
    }

    fn position(&self, time: f64) -> f64 {
        let e = (PI * time.ln_1p() / (2.0 * ANGLE)).exp();
        (e - Self::Q) / (self.end / Self::Q - e)
    }

    fn time(&self, position: f64) -> f64 {
        let e = (Self::Q + position * self.end / Self::Q) / (1.0 + position);
        (2.0 * ANGLE / PI * e.ln()).exp_m1()
    }

    fn length(&self, last: f64) -> f64 {
        (self.position(last) / self.position(0.0)).ln()
    }
}

/// The largest error of the path that is rebuilt from `count` of its points.
fn rebuilt(task: &Task, width: usize, points: &[State<f64>], middle: &[f64], count: usize) -> f64 {
    let chart = Chart::new(TIME);
    let end = chart.position(TIME);
    let nodes = rates(count, chart.length(TIME).exp());
    let mut saved: Vec<(f64, f64)> = nodes.iter().map(|&node| (chart.time(node * end), node)).collect();
    saved.sort_by(|a, b| a.0.total_cmp(&b.0));
    let states = path(task, Activation::Tanh, width, &saved.iter().map(|s| s.0).collect::<Vec<_>>());
    let nodes: Vec<f64> = saved.iter().map(|s| s.1).collect();
    times(TIME)
        .iter()
        .zip(points)
        .map(|(&time, point)| {
            let factors = weights(chart.position(time) / end, &nodes);
            let guess: Vec<f64> = (0..middle.len())
                .map(|i| middle[i] + factors.iter().zip(&states).map(|(a, s)| a * (s[i] - middle[i])).sum::<f64>())
                .collect();
            distance(point, &guess)
        })
        .fold(0.0, f64::max)
}

const ACCURACIES: [f64; 4] = [1e-1, 1e-2, 1e-3, 1e-4];
const POWERS: [&str; 4] = ["10⁻¹", "10⁻²", "10⁻³", "10⁻⁴"];
const WIDTHS: [usize; 4] = [16, 64, 256, 1024];
/// The number of saved points from which the path is rebuilt.
const SAVED: usize = 14;

/// What is measured on the lines in complex time at one width.
struct Extended {
    widest: f64,
    /// The distance from the path of the points that are reached through complex times.
    gap: f64,
    bounds: Vec<f64>,
    error: f64,
    promise: f64,
}

fn extended(task: &Task, width: usize) -> Extended {
    let points = path(task, Activation::Tanh, width, &times(TIME));
    let middle = &points[SAMPLES / 2];
    let lines: Vec<(f64, f64, f64)> = thread::scope(|scope| {
        let lines: Vec<_> = (1..=4)
            .map(|i| scope.spawn(move || line(task, width, ANGLE * f64::from(i) / 4.0, middle)))
            .collect();
        lines
            .into_iter()
            .map(|line| line.join().unwrap_or((f64::INFINITY, f64::INFINITY, f64::INFINITY)))
            .collect()
    });
    let largest = |values: &mut dyn Iterator<Item = f64>| values.fold(0.0, f64::max);
    let size = largest(&mut lines.iter().map(|l| l.1).chain(points.iter().map(|p| distance(p, middle))));
    let (extent, length) = (extent(&points), Chart::new(TIME).length(TIME) + 4f64.ln());
    Extended {
        widest: largest(&mut lines.iter().map(|l| l.0)),
        gap: largest(&mut lines.iter().map(|l| l.2)),
        bounds: ACCURACIES
            .iter()
            .map(|accuracy| (2.0 / (PI * PI) * length * (2.0 * size / (accuracy * extent)).ln()).ceil())
            .collect(),
        error: rebuilt(task, width, &points, middle, SAVED) / extent,
        promise: 2.0 * size / extent * (-PI * PI * SAVED as f64 / (2.0 * length)).exp(),
    }
}

fn run() -> Vec<Finding> {
    let (task, random) = (&Task::new(false), &Task::new(true));
    let mut cases: Vec<_> = WIDTHS.map(|width| (task, Activation::Tanh, width, TIME)).to_vec();
    cases.extend([(task, Activation::Relu, 16, TIME), (task, Activation::Relu, 1024, TIME)]);
    cases.extend([(random, Activation::Tanh, 256, TIME), (task, Activation::Tanh, 256, 4.0)]);
    cases.push((task, Activation::Tanh, 256, 40.0));
    // The largest networks take the longest, so each has a thread.
    let measured: Vec<Vec<(usize, usize)>> = thread::scope(|scope| {
        let runs: Vec<_> = cases
            .iter()
            .map(|&(task, activation, width, last)| {
                scope.spawn(move || dimensions(&path(task, activation, width, &times(last)), &ACCURACIES))
            })
            .collect();
        runs.into_iter().map(|run| run.join().unwrap_or_else(|_| vec![(0, 0); 4])).collect()
    });
    let mut findings = Vec::new();
    let mut add = |name: String, value: f64, expected: Expected| findings.push(Finding { name, value, expected });
    let near = |value: f64| Expected::Near { value, within: 1.0 };
    for (width, dimensions) in WIDTHS.iter().zip(&measured) {
        for ((power, dimension), value) in POWERS.iter().zip(dimensions).zip([2.0, 6.0, 9.0, 13.0]) {
            add(
                format!("tanh, width {width}: principal components for the accuracy {power}"),
                dimension.0 as f64,
                near(value),
            );
        }
    }
    for width in [16, 64, 256] {
        let extended = extended(task, width);
        add(
            format!("tanh, width {width}: largest imaginary part of the input of a unit in complex time, of π/2 = 1.571"),
            extended.widest,
            Expected::AtMost(FRAC_PI_2),
        );
        add(
            format!("tanh, width {width}: distance from the path of its points that are reached through complex times"),
            extended.gap,
            Expected::AtMost(1e-5),
        );
        for (index, value) in [(1, 17.0), (3, 31.0)] {
            let power = POWERS[index];
            add(
                format!("tanh, width {width}: bound of the theorem at the accuracy {power}"),
                extended.bounds[index],
                near(value),
            );
        }
        add(
            format!("tanh, width {width}: error of the path rebuilt from {SAVED} of its points"),
            extended.error,
            Expected::AtMost(extended.promise),
        );
    }
    let names = ["training up to the time 4", "training up to the time 40"];
    add(
        "tanh, width 256, random labels: principal components for the accuracy 10⁻⁴".into(),
        measured[6][3].0 as f64,
        near(16.0),
    );
    for (name, (dimensions, value)) in names.iter().zip(measured[7..].iter().zip([4.0, 8.0])) {
        add(
            format!("tanh, width 256, {name}: principal components for the accuracy 10⁻⁴"),
            dimensions[3].0 as f64,
            near(value),
        );
    }
    for (width, dimensions) in [16, 1024].iter().zip(&measured[4..]) {
        add(
            format!("ReLU, width {width}: dimensions that the path needs at least at the accuracy 10⁻⁴"),
            dimensions[3].1 as f64,
            Expected::AtLeast(50.0),
        );
    }
    for ((power, dimension), (value, within)) in POWERS
        .iter()
        .zip(&measured[5])
        .zip([(3.0, 1.0), (7.0, 1.0), (21.0, 3.0), (82.0, 5.0)])
    {
        add(
            format!("ReLU, width 1024: principal components for the accuracy {power}"),
            dimension.0 as f64,
            Expected::Near { value, within },
        );
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_complex_tangent_agrees_with_the_real_one_and_with_its_equation() {
        let z = Complex { re: 0.7, im: 0.9 };
        assert!((Complex::real(0.7).tanh() - Complex::real(0.7f64.tanh())).square() < 1e-30);
        // The derivative of tanh is 1 − tanh². The error of the difference is of the third order in the step.
        let step = Complex { re: 1e-5, im: 2e-5 };
        let slope = ((z + step).tanh() - (z - step).tanh()).scale(0.5);
        let equation = (Complex::real(1.0) - z.tanh() * z.tanh()) * step;
        assert!((slope - equation).square() < 1e-26);
    }

    #[test]
    fn the_velocity_is_the_gradient_times_the_width() {
        let task = Task::new(false);
        let state = start(5);
        let loss = |state: &[f64]| -> f64 {
            let errors = task.inputs.iter().zip(&task.labels).map(|(x, y)| {
                let output: f64 = state
                    .chunks_exact(INPUTS + 1)
                    .map(|unit| unit[INPUTS] * unit.iter().zip(x).map(|(w, x)| w * x).sum::<f64>().tanh())
                    .sum();
                (output / 5.0 - y).powi(2)
            });
            errors.sum::<f64>() / (2 * EXAMPLES) as f64
        };
        let (speed, _) = velocity(&task, Activation::Tanh, &state);
        for (i, speed) in speed.iter().enumerate() {
            let (mut up, mut down) = (state.clone(), state.clone());
            up[i] += 1e-5;
            down[i] -= 1e-5;
            assert!((speed + 5.0 * (loss(&up) - loss(&down)) / 2e-5).abs() < 1e-8);
        }
    }

    #[test]
    fn a_function_that_is_bounded_in_the_region_is_rebuilt_within_the_bound() {
        let chart = Chart::new(TIME);
        let end = chart.position(TIME);
        assert!((chart.time(chart.position(37.0)) - 37.0).abs() < 1e-9);
        // The power has an absolute value of at most (1 + T)^0.3 e^(0.3 ANGLE) in the region.
        let g = |time: f64| (1.0 + time).powf(0.3);
        let size = g(TIME) * (0.3 * ANGLE).exp();
        for count in [4, 8, 16] {
            let nodes = rates(count, chart.length(TIME).exp());
            let bound = 2.0 * size * (-PI * PI * count as f64 / (2.0 * (chart.length(TIME) + 4f64.ln()))).exp();
            for time in times(TIME) {
                let factors = weights(chart.position(time) / end, &nodes);
                let guess: f64 = factors.iter().zip(&nodes).map(|(a, node)| a * g(chart.time(node * end))).sum();
                assert!((guess - g(time)).abs() < bound);
            }
        }
    }
}
