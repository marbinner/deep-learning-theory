//! Transfer of a fixed discovery forecast across input laws and targets.
//! The predictor has access only to the sample on A, the initialized
//! weights, the common signal norm and the stipulated input moments.
use super::super::{D, Expansion, Output, Unit, VERTICES, dot, pass, rotate, rotation, update_layers};
use super::{Activation, Atom, HORIZON, Rng, Schedule, Study, Task, Trace, derivatives, initialization};
use std::f64::consts::{SQRT_2, TAU};

pub const SIZES: [usize; 3] = [1024, 8192, 65536];
pub const ARMS: [Schedule; 4] = [Schedule::Narrow, Schedule::Common, Schedule::Matched, Schedule::Fast];
const BETA: f64 = 0.5;
const LEVEL: f64 = 0.1 * BETA * BETA / 2.;
const ACT: Activation = Activation::Smooth;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Triple,
    Disjoint,
    Overlap,
    Five,
    Circle3,
    Circle5,
    Even,
}
pub const TARGETS: [Target; 7] = [
    Target::Triple,
    Target::Disjoint,
    Target::Overlap,
    Target::Five,
    Target::Circle3,
    Target::Circle5,
    Target::Even,
];

pub struct Transfer {
    pub study: Study,
    contrast: [f64; VERTICES],
}

impl Transfer {
    pub fn new(seed: u64, target: Target) -> Self {
        let mut rng = Rng::new(seed + 10000);
        let sign = if rng.uniform() < 0.5 { 1. } else { -1. };
        let phase = rng.uniform() * TAU;
        let axes = rotation(seed);
        let mut contrast = [0.; VERTICES];
        let mut population = Vec::with_capacity(VERTICES);
        for (i, direction) in contrast.iter_mut().enumerate() {
            let v: [f64; D] = std::array::from_fn(|j| if i & (1 << j) == 0 { 1. } else { -1. });
            let first = v[0] * v[1] * v[2];
            let (x, signal) = match target {
                Target::Triple => (v, first),
                Target::Even => (v, v[0] * v[1]),
                Target::Five => (v, first * v[3] * v[4]),
                Target::Disjoint | Target::Overlap => {
                    let other = if target == Target::Overlap {
                        v[0] * v[1] * v[3]
                    } else {
                        v[3] * v[4] * v[5]
                    };
                    *direction = sign * (first - other) / SQRT_2;
                    (v, (first + other) / SQRT_2)
                }
                Target::Circle3 | Target::Circle5 => {
                    let angle = TAU * i as f64 / VERTICES as f64;
                    let mut x = [0.; D];
                    for (pair, k) in x.chunks_exact_mut(2).zip([1., 11., 31., 53.]) {
                        let (s, c) = (angle * k).sin_cos();
                        pair.copy_from_slice(&[SQRT_2 * c, SQRT_2 * s]);
                    }
                    let k = if target == Target::Circle3 { 3. } else { 5. };
                    let (s, c) = (angle * k + phase).sin_cos();
                    *direction = sign * SQRT_2 * s;
                    (x, SQRT_2 * c)
                }
            };
            population.push(Atom {
                x: rotate(&x, &axes).map(|z| z / (D as f64).sqrt()),
                mass: 1. / VERTICES as f64,
                moment: BETA * sign * signal / VERTICES as f64,
            });
        }
        let mut task = Task {
            seed,
            beta: BETA,
            sizes: SIZES.to_vec(),
            inputs: vec![],
            population,
        };
        let (mut second, mut means, mut differences) = (vec![], vec![], vec![]);
        let mut indices = Rng::new(seed + 20000);
        let mut labels = [Rng::new(seed + 30000), Rng::new(seed + 50000)];
        let mut counts = [0u32; VERTICES];
        let mut sums = [[0i32; VERTICES]; 2];
        let mut seen = 0;
        for n in SIZES {
            while seen < n {
                let i = (indices.uniform() * VERTICES as f64) as usize;
                counts[i] += 1;
                let p = task.population[i];
                for (rng, sum) in labels.iter_mut().zip(&mut sums) {
                    sum[i] += if rng.uniform() < 0.5 * (1. + p.moment / p.mass) { 1 } else { -1 };
                }
                seen += 1;
            }
            let mut a = vec![];
            let mut b = vec![];
            let mut exact = vec![];
            let mut diff = [0.; VERTICES];
            for (i, p) in task.population.iter().enumerate() {
                if counts[i] != 0 {
                    let mass = counts[i] as f64 / n as f64;
                    let row = |moment| Atom { x: p.x, mass, moment };
                    a.push(row(sums[0][i] as f64 / n as f64));
                    b.push(row(sums[1][i] as f64 / n as f64));
                    exact.push(row(mass * p.moment / p.mass));
                    diff[i] = (sums[0][i] - sums[1][i]) as f64 / n as f64;
                }
            }
            task.inputs.push(a);
            second.push(b);
            means.push(exact);
            differences.push(diff);
        }
        Self {
            study: Study {
                task,
                second,
                means,
                differences,
            },
            contrast,
        }
    }

    /// Difference mode for the two sums and sine mode for the circles.
    /// Zero on tasks where this diagnostic is unused.
    pub fn contrast(&self, trace: &Trace, checkpoint: usize) -> f64 {
        self.contrast.iter().zip(trace.values[checkpoint]).map(|(q, y)| q * y).sum::<f64>() / (VERTICES as f64 * BETA)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Times {
    pub raw: usize,
    pub centered: usize,
    pub fixed: usize,
    pub diagonal: usize,
    pub moving: usize,
    pub median: usize,
}

impl Schedule {
    pub fn work_budget(self) -> usize {
        match self {
            Self::Narrow | Self::Fast => 4096,
            _ => 1024,
        }
    }

    pub(super) fn hidden_factor(self) -> f64 {
        if matches!(self, Self::Matched | Self::Fast) { 4. } else { 1. }
    }

    fn median(self, i: usize) -> usize {
        match self {
            Self::Narrow => [485, 803, 1273][i],
            Self::Common => [479, 603, 788][i],
            Self::Matched => [226, 292, 380][i],
            Self::Fast => Self::Narrow.median(i).div_ceil(2),
            Self::Wide => unreachable!(),
        }
    }

    pub fn gain_forecast(self, moving: usize, n: usize) -> Option<f64> {
        let k = match self {
            Self::Narrow => 90.,
            Self::Common => 60.,
            Self::Matched => 95.,
            _ => return None,
        };
        let learned = if moving > HORIZON {
            0.
        } else {
            1. / (1. + (1.5 * moving as f64 / self.work_budget() as f64).powi(8))
        };
        Some(learned - 3. * k / n as f64)
    }
}

fn crossing(map: &Expansion, step: f64) -> usize {
    let mut time = HORIZON + 1;
    map.visit(step, HORIZON, |t, z| {
        assert!(z.quadratic.is_finite());
        if z.quadratic >= LEVEL {
            time = t;
            return true;
        }
        false
    });
    time
}

struct Measurements<const M: usize> {
    centered: [f64; M],
    fixed: [f64; M],
    speed: [f64; M],
}

// X includes 1/sqrt(d), so ||X||=1 and E[XXᵀ]=I/d. The control
// excludes the diagonal of the double sum, even at repeated inputs.
fn correlations<const M: usize>(model: &[Unit; M], sample: &[Atom], n: usize) -> Measurements<M> {
    assert!(n > 1);
    let mut yx = [0.; D];
    let mut xg = [[0.; D]; M];
    let mut yg = [0.; M];
    let mut slope = [[0.; D]; M];
    for row in sample {
        for (v, &x) in yx.iter_mut().zip(&row.x) {
            *v += row.moment * x;
        }
        for j in 0..M {
            let z = model[j].pre(&row.x);
            let g = ACT.evaluate(z).1 - 0.5;
            let h = ACT.second(z);
            yg[j] += row.moment * g;
            for (k, &x) in row.x.iter().enumerate() {
                xg[j][k] += row.mass * x * g;
                slope[j][k] += row.moment * h * x;
            }
        }
    }
    let scale = 1. / (M as f64).sqrt();
    Measurements {
        centered: yg.map(|v| scale * v),
        fixed: std::array::from_fn(|j| scale * (yg[j] - D as f64 * (n as f64 * dot(&yx, &xg[j]) - yg[j]) / (n - 1) as f64)),
        speed: slope.map(|v| 4. * dot(&v, &v) / (M * M) as f64),
    }
}

/// The hidden displacements in the surrogate can be contracted with
/// the direction of the derivative correlation. Only a, b, v evolve.
fn moving_time<const M: usize>(map: &Expansion, mut v: [f64; M], speed: [f64; M], step: f64, hidden_step: f64) -> usize {
    let mut a = [0.; M];
    let mut b = [0.; M];
    let mut da = [0.; M];
    for t in 0..=HORIZON {
        let mut drop = 0.;
        for j in 0..M {
            let fa = map.gram[j * M..(j + 1) * M].iter().zip(&a).map(|(r, w)| r * w).sum::<f64>();
            let corr = b[j] * v[j];
            drop += a[j] * (corr - 0.5 * fa);
            da[j] = map.force[j] + corr - fa;
            let factor = hidden_step * a[j];
            (b[j], v[j]) = (b[j] + factor * v[j], v[j] + factor * b[j] * speed[j]);
        }
        assert!(drop.is_finite());
        if drop >= LEVEL {
            return t;
        }
        for (w, change) in a.iter_mut().zip(da) {
            *w += step * change;
        }
    }
    HORIZON + 1
}

fn forecast<const M: usize>(seed: u64, sample: &[Atom], i: usize, arm: Schedule) -> Times {
    let (model, _) = initialization::<M>(seed, 0);
    let step = initialization::<8>(seed, 0).1;
    let hidden = arm.hidden_factor();
    let (mut map, _) = derivatives(&model, ACT, sample);
    let f = correlations(&model, sample, SIZES[i]);
    let moving = moving_time(&map, f.fixed, f.speed, step, hidden * step);
    for x in &mut map.strength {
        *x *= hidden;
    }
    let raw = crossing(&map, step);
    let mut score = |c: [f64; M]| {
        for (s, v) in map.strength.iter_mut().zip(c) {
            *s = hidden * v * v;
        }
        crossing(&map, step)
    };
    let centered = score(f.centered);
    let fixed = score(f.fixed);
    for (j, row) in map.gram.chunks_exact_mut(M).enumerate() {
        let diagonal = row[j];
        row.fill(0.);
        row[j] = diagonal;
    }
    Times {
        raw,
        centered,
        fixed,
        moving,
        diagonal: crossing(&map, step),
        median: arm.median(i),
    }
}

impl Task {
    pub fn transfer_forecast(&self, i: usize, schedule: Schedule) -> Times {
        assert_eq!(self.beta, BETA);
        assert_eq!(self.sizes[i], SIZES[i]);
        let sample = &self.inputs[i];
        match schedule {
            Schedule::Narrow | Schedule::Fast => forecast::<8>(self.seed, sample, i, schedule),
            Schedule::Common | Schedule::Matched => forecast::<32>(self.seed, sample, i, schedule),
            Schedule::Wide => panic!("this study holds the readout step fixed"),
        }
    }

    /// Single-thread timing path without any population scores.
    pub fn fit_transfer(&self, i: usize, schedule: Schedule) -> f64 {
        match schedule {
            Schedule::Narrow | Schedule::Fast => self.fit_budget::<8>(i, schedule),
            Schedule::Common | Schedule::Matched => self.fit_budget::<32>(i, schedule),
            Schedule::Wide => unreachable!(),
        }
    }

    fn fit_budget<const M: usize>(&self, i: usize, schedule: Schedule) -> f64 {
        let (mut model, _) = initialization::<M>(self.seed, 0);
        let step = initialization::<8>(self.seed, 0).1;
        let mut out = Output::default();
        for _ in 0..schedule.work_budget() {
            let gradient = pass::<M, true>(&model, ACT, &self.inputs[i], &mut out);
            update_layers(&mut model, &gradient, step, schedule.hidden_factor() * step);
        }
        model.iter().map(|u| u.a).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Separate seeds for checking the generator and forecasts.
    #[test]
    fn geometry_and_target_moments() {
        for target in TARGETS {
            let data = Transfer::new(920001, target);
            let p = &data.study.task.population;
            let average = |f: &dyn Fn(&Atom) -> f64| p.iter().map(|a| a.mass * f(a)).sum::<f64>();
            let y = |a: &Atom| a.moment / a.mass;
            assert!(p.iter().all(|a| (dot(&a.x, &a.x) - 1.).abs() < 1e-12 && y(a).abs() < 1.));
            assert!((average(&|a| y(a).powi(2)) - BETA * BETA).abs() < 1e-12);
            assert!(average(&y).abs() < 1e-12);
            for j in 0..D {
                assert!(average(&|a| y(a) * a.x[j]).abs() < 1e-12);
                for k in 0..D {
                    let expected = if j == k { 1. / D as f64 } else { 0. };
                    assert!((average(&|a| a.x[j] * a.x[k]) - expected).abs() < 1e-12);
                }
            }
            for (i, row) in p.iter().enumerate() {
                let other = if matches!(target, Target::Circle3 | Target::Circle5) {
                    i ^ 128
                } else {
                    i ^ 255
                };
                let rel = if target == Target::Even { 1. } else { -1. };
                assert!((y(row) - rel * y(&p[other])).abs() < 1e-12);
                assert!((dot(&row.x, &p[other].x) + 1.).abs() < 1e-12);
            }
            let mut projection = 0.;
            let mut length = 0.;
            for (a, z) in p.iter().zip(data.contrast) {
                projection += a.moment * z;
                length += a.mass * z * z;
            }
            assert!(projection.abs() < 1e-12);
            let expected = if matches!(target, Target::Triple | Target::Five | Target::Even) {
                0.
            } else {
                1.
            };
            assert!((length - expected).abs() < 1e-12);
        }
    }

    #[test]
    fn fixed_sensitivity_gives_the_affine_forecast_without_the_scoring_data() {
        let mut task = Transfer::new(920002, Target::Disjoint).study.task;
        let expected = task.transfer_forecast(0, Schedule::Matched);
        task.population.clear();
        assert_eq!(task.transfer_forecast(0, Schedule::Matched), expected);
        let (model, _) = initialization::<32>(task.seed, 0);
        let step = initialization::<8>(task.seed, 0).1;
        let s = &task.inputs[0];
        let f = correlations(&model, s, SIZES[0]);
        let (map, _) = derivatives(&model, ACT, s);
        assert_eq!(moving_time(&map, f.fixed, [0.; 32], step, 4. * step), expected.fixed);
    }

    #[test]
    fn linear_control_excludes_each_example_even_with_duplicates() {
        let seed = 920003;
        let data = Transfer::new(seed, Target::Circle3);
        let p = &data.study.task.population;
        let (model, _) = initialization::<8>(seed, 0);
        let indices = [2, 2, 4, 10, 4];
        let y = [1., -1., -1., 1., -1.];
        let sample = [
            Atom {
                x: p[2].x,
                mass: 0.4,
                moment: 0.,
            },
            Atom {
                x: p[4].x,
                mass: 0.4,
                moment: -0.4,
            },
            Atom {
                x: p[10].x,
                mass: 0.2,
                moment: 0.2,
            },
        ];
        let f = correlations(&model, &sample, 5);
        for (j, u) in model.iter().enumerate() {
            let mut total = 0.;
            for (i, &idx) in indices.iter().enumerate() {
                let g = ACT.evaluate(u.pre(&p[idx].x)).1 - 0.5;
                total += y[i] * g / 5.;
                for (k, &other) in indices.iter().enumerate() {
                    if k != i {
                        total -= D as f64 * g * y[k] * dot(&p[idx].x, &p[other].x) / 20.;
                    }
                }
            }
            assert!((total / (8f64).sqrt() - f.fixed[j]).abs() < 1e-12);
        }
    }
}
