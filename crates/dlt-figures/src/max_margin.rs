//! Gradient descent on the logistic loss for points in the plane that a line through the
//! origin separates: the line that its weight vector defines after a number of steps, next to
//! the line of the maximum-margin classifier.

use std::cell::RefCell;

use crate::chart::{Axis, Chart, Column, Mark, Scale, Series};
use crate::rng::Rng;
use crate::{Args, Control, Figure, Kind};

pub static FIGURE: Figure = Figure {
    id: "gradient-descent-maximum-margin",
    title: "Gradient descent on separable data turns towards the maximum-margin separator",
    about: "Ten points in the plane, five of each class, are drawn around two opposite centres. They are drawn again \
            until a line through the origin separates the classes with a margin of at least 0.3, and until the \
            first step of gradient descent points at least 15 degrees away from the maximum-margin direction, so \
            that there is a turn to see. A linear classifier without a bias is fitted by gradient descent on the \
            sum of the logistic losses, from the weight vector zero, with half of the largest learning rate for \
            which the theorem holds. A separator is the set of inputs at which a classifier is undecided: the \
            line at a right angle to its weight vector. The grey line through the origin is the separator of the \
            maximum-margin classifier, which is computed exactly by trying every set of one or two points as the \
            points nearest to it, and the two grey lines beside it are the edges of its margin. The coloured \
            line is a simulation: the separator of gradient descent after the chosen number of steps. In some samples its direction passes the maximum-margin one on the way \
            and comes back from the other side: the theorem is about the limit. The two axes do not have the same \
            scale, so right angles and distances in the picture are not those of the plane.",
    file: file!(),
    controls: &[Control {
        name: "steps",
        label: "Steps of gradient descent",
        kind: Kind::Steps(&[
            ("1", 1.0),
            ("10", 10.0),
            ("100", 100.0),
            ("1000", 1000.0),
            ("10 000", 10_000.0),
            ("100 000", 100_000.0),
        ]),
        default: 2.0,
    }],
    sampled: true,
    build: crate::Build::Code(build),
};

/// A point of the plane with its class, `+1` or `-1`.
pub type Point = ([f64; 2], f64);

/// The number of points of each class.
const EACH: usize = 5;

/// The smallest margin of a dataset that is shown.
const MARGIN: f64 = 0.3;

/// The smallest angle, in degrees, between the first step of gradient descent and the
/// maximum-margin direction in a dataset that is shown.
const TURN: f64 = 15.0;

/// The seed of the data that the page opens on: a sample in which the direction comes closer
/// with every number of steps that can be chosen.
const FIRST: u64 = 1;

/// The numbers of steps after which the weight vector is kept.
const KEPT: [usize; 6] = [1, 10, 100, 1000, 10_000, 100_000];

/// The data for a seed: points around `(1.6, 0.5)` for one class and around its opposite for
/// the other, drawn again until a line through the origin separates them widely enough and
/// gradient descent does not start out in the maximum-margin direction.
pub fn data(seed: u64) -> Vec<Point> {
    let mut rng = Rng::new(seed);
    loop {
        let mut points = Vec::with_capacity(2 * EACH);
        for class in [1.0, -1.0] {
            for _ in 0..EACH {
                let x = [1.6 + 1.1 * rng.normal(), 0.5 + 1.1 * rng.normal()];
                points.push(([class * x[0], class * x[1]], class));
            }
        }
        let inside = points.iter().all(|(x, _)| x[0].abs() < 3.8 && x[1].abs() < 2.8);
        let wide = |w: [f64; 2]| 1.0 / norm(w) >= MARGIN && angle(first_step(&points), w) >= TURN;
        if inside && maximum_margin(&points).is_some_and(wide) {
            return points;
        }
    }
}

fn norm(w: [f64; 2]) -> f64 {
    w[0].hypot(w[1])
}

/// The direction of the first step of gradient descent from zero: the sum of the points,
/// each with the sign of its class.
fn first_step(points: &[Point]) -> [f64; 2] {
    points
        .iter()
        .fold([0.0, 0.0], |sum, &(x, y)| [sum[0] + y * x[0], sum[1] + y * x[1]])
}

/// The weight vector of the maximum-margin classifier without a bias: the shortest `w` with
/// `y w·x ≥ 1` for every point. `None` if no line through the origin separates the classes.
///
/// At the solution one or two of the constraints hold with equality and determine it. So the
/// solution is the shortest among the candidates that every such set gives and that satisfy
/// all constraints.
pub fn maximum_margin(points: &[Point]) -> Option<[f64; 2]> {
    let rows: Vec<[f64; 2]> = points.iter().map(|&(x, y)| [y * x[0], y * x[1]]).collect();
    let feasible = |w: [f64; 2]| rows.iter().all(|row| row[0] * w[0] + row[1] * w[1] >= 1.0 - 1e-9);
    let mut best: Option<[f64; 2]> = None;
    let mut consider = |w: [f64; 2]| {
        if w[0].is_finite() && w[1].is_finite() && feasible(w) && best.is_none_or(|other| norm(w) < norm(other)) {
            best = Some(w);
        }
    };
    for (i, a) in rows.iter().enumerate() {
        let square = a[0] * a[0] + a[1] * a[1];
        consider([a[0] / square, a[1] / square]);
        for b in &rows[i + 1..] {
            let determinant = a[0] * b[1] - a[1] * b[0];
            consider([(b[1] - a[1]) / determinant, (a[0] - b[0]) / determinant]);
        }
    }
    best
}

/// The largest learning rate of the theorem for the logistic loss, whose derivative is
/// Lipschitz with constant 1/4: `8 / σ²`, with `σ` the largest singular value of the data.
pub fn largest_rate(points: &[Point]) -> f64 {
    let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
    for (x, _) in points {
        a += x[0] * x[0];
        b += x[0] * x[1];
        c += x[1] * x[1];
    }
    // The largest eigenvalue of the two-by-two matrix XᵀX.
    let top = (a + c) / 2.0 + (((a - c) / 2.0).powi(2) + b * b).sqrt();
    8.0 / top
}

/// The weight vector of gradient descent on the sum of the logistic losses, from zero, after
/// each of the numbers of steps in `kept`, which must increase.
pub fn descend(points: &[Point], rate: f64, kept: &[usize]) -> Vec<[f64; 2]> {
    let mut w = [0.0, 0.0];
    let mut out = Vec::with_capacity(kept.len());
    let mut step = 0;
    for &until in kept {
        while step < until {
            let mut gradient = [0.0, 0.0];
            for &(x, y) in points {
                // The derivative of log(1 + exp(-u)) at the margin u = y w·x.
                let slope = -1.0 / (1.0 + (y * (w[0] * x[0] + w[1] * x[1])).exp());
                gradient[0] += slope * y * x[0];
                gradient[1] += slope * y * x[1];
            }
            w[0] -= rate * gradient[0];
            w[1] -= rate * gradient[1];
            step += 1;
        }
        out.push(w);
    }
    out
}

/// The angle between two vectors, in degrees.
pub fn angle(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] * b[0] + a[1] * b[1]) / (norm(a) * norm(b)))
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

/// What is computed for a seed.
struct Run {
    seed: u64,
    points: Vec<Point>,
    best: [f64; 2],
    weights: Vec<[f64; 2]>,
}

thread_local! {
    /// The last run, which stays the same while the reader changes the number of steps.
    static LAST: RefCell<Option<Run>> = const { RefCell::new(None) };
}

/// The line through the origin at a right angle to `w`, as two far points.
fn separator(w: [f64; 2]) -> Vec<(f64, f64)> {
    let far = 40.0 / norm(w);
    vec![(far * w[1], -far * w[0]), (-far * w[1], far * w[0])]
}

/// The two lines on which `w·x` is `1` and `-1`: the edges of the margin of the classifier
/// with the weight vector `w`, each as two far points.
fn margin_edges(w: [f64; 2]) -> Vec<(f64, f64)> {
    let square = w[0] * w[0] + w[1] * w[1];
    let far = 40.0 / norm(w);
    let edge = |side: f64| {
        let nearest = (side * w[0] / square, side * w[1] / square);
        [
            (nearest.0 + far * w[1], nearest.1 - far * w[0]),
            (nearest.0 - far * w[1], nearest.1 + far * w[0]),
        ]
    };
    [&edge(1.0)[..], &[(f64::NAN, f64::NAN)], &edge(-1.0)[..]].concat()
}

/// The height of that line at the horizontal position `x`, if the line is not upright.
fn height(w: [f64; 2], x: f64) -> Option<f64> {
    (w[1].abs() > 1e-9 * w[0].abs()).then(|| -w[0] * x / w[1])
}

fn build(args: &Args) -> Chart {
    let steps = args.values[0] as usize;
    let which = KEPT.iter().position(|&kept| kept == steps).unwrap_or(2);
    LAST.with_borrow_mut(|last| {
        if !matches!(last, Some(run) if run.seed == args.seed) {
            let points = data(args.seed.wrapping_add(FIRST));
            let best = maximum_margin(&points).expect("the data is separable");
            let weights = descend(&points, largest_rate(&points) / 2.0, &KEPT);
            *last = Some(Run {
                seed: args.seed,
                points,
                best,
                weights,
            });
        }
        let run = last.as_ref().expect("the run was just made");
        let w = run.weights[which];
        let apart = angle(w, run.best);

        let mut order: Vec<usize> = (0..run.points.len()).collect();
        order.sort_by(|&i, &j| run.points[i].0[0].total_cmp(&run.points[j].0[0]));
        let class = |wanted: f64| -> Vec<Option<f64>> {
            order
                .iter()
                .map(|&i| (run.points[i].1 == wanted).then_some(run.points[i].0[1]))
                .collect()
        };
        let along = |w: [f64; 2]| -> Vec<Option<f64>> { order.iter().map(|&i| height(w, run.points[i].0[0])).collect() };

        Chart {
            x: Axis {
                title: "First coordinate of the input".to_string(),
                min: -4.0,
                max: 4.0,
                scale: Scale::Linear,
                ticks: (-4..=4).map(f64::from).collect(),
            },
            y: Axis {
                title: "Second coordinate of the input".to_string(),
                min: -3.0,
                max: 3.0,
                scale: Scale::Linear,
                ticks: (-3..=3).map(f64::from).collect(),
            },
            lead: vec!["First coordinate".to_string()],
            columns: order
                .iter()
                .map(|&i| Column {
                    x: run.points[i].0[0],
                    cells: vec![format!("{:.2}", run.points[i].0[0])],
                })
                .collect(),
            series: vec![
                Series {
                    name: "Maximum-margin separator".to_string(),
                    slot: 0,
                    mark: Mark::Line,
                    curve: separator(run.best),
                    base: Vec::new(),
                    values: along(run.best),
                    label: None,
                },
                Series {
                    name: "Its margin: the widest band around a separator that holds no point".to_string(),
                    slot: 0,
                    mark: Mark::Line,
                    curve: margin_edges(run.best),
                    base: Vec::new(),
                    values: vec![None; order.len()],
                    label: None,
                },
                Series {
                    name: format!(
                        "Separator of gradient descent after {} step{}, {} from the maximum-margin one",
                        spaced(steps),
                        if steps == 1 { "" } else { "s" },
                        degrees(apart)
                    ),
                    slot: 1,
                    mark: Mark::Line,
                    curve: separator(w),
                    base: Vec::new(),
                    values: along(w),
                    label: None,
                },
                Series {
                    name: "Points of the class +1".to_string(),
                    slot: 2,
                    mark: Mark::Dots,
                    curve: Vec::new(),
                    base: Vec::new(),
                    values: class(1.0),
                    label: None,
                },
                Series {
                    name: "Points of the class −1".to_string(),
                    slot: 3,
                    mark: Mark::Dots,
                    curve: Vec::new(),
                    base: Vec::new(),
                    values: class(-1.0),
                    label: None,
                },
            ],
            rules: Vec::new(),
            alt: format!(
                "Ten points in the plane in two classes, with two lines through the origin that separate the classes. The line of gradient descent after {} steps is {} away from the line of the maximum-margin classifier. After 1 step it is {} away, and after 100 000 steps {}.",
                spaced(steps),
                degrees(apart),
                degrees(angle(run.weights[0], run.best)),
                degrees(angle(run.weights[KEPT.len() - 1], run.best)),
            ),
        }
    })
}

/// A number of steps with a space between the thousands.
fn spaced(steps: usize) -> String {
    if steps >= 10_000 {
        format!("{} {:03}", steps / 1000, steps % 1000)
    } else {
        steps.to_string()
    }
}

/// An angle to a tenth of a degree, or to a hundredth below one degree.
fn degrees(angle: f64) -> String {
    if angle < 1.0 {
        format!("{angle:.2}°")
    } else {
        format!("{angle:.1}°")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smallest margin of the points for the unit vector at the given angle in degrees.
    fn margin(points: &[Point], direction: f64) -> f64 {
        let (sine, cosine) = direction.to_radians().sin_cos();
        points
            .iter()
            .map(|&(x, y)| y * (cosine * x[0] + sine * x[1]))
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn the_maximum_margin_classifier_has_the_largest_margin_of_all_directions() {
        for seed in 0..40 {
            let points = data(seed);
            let best = maximum_margin(&points).unwrap();
            let found = 1.0 / norm(best);
            assert!(found >= MARGIN, "seed {seed}: margin {found}");
            // Its own margin is what its length says.
            let direction = best[1].atan2(best[0]).to_degrees();
            assert!((margin(&points, direction) - found).abs() < 1e-9, "seed {seed}");
            // No direction on a fine grid does better.
            let finest = (0..36_000)
                .map(|k| margin(&points, f64::from(k) / 100.0))
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(
                finest <= found + 1e-9 && finest > found - 1e-4,
                "seed {seed}: {finest} against {found}"
            );
        }
    }

    #[test]
    fn the_nearest_points_lie_on_the_edges_of_the_margin_and_none_lies_between_them() {
        for seed in 0..10 {
            let points = data(seed);
            let w = maximum_margin(&points).unwrap();
            let edges = margin_edges(w);
            // Both ends of each edge satisfy its equation.
            for (end, side) in [(edges[0], 1.0), (edges[1], 1.0), (edges[3], -1.0), (edges[4], -1.0)] {
                assert!((w[0] * end.0 + w[1] * end.1 - side).abs() < 1e-9, "seed {seed}");
            }
            let margins: Vec<f64> = points.iter().map(|&(x, y)| y * (w[0] * x[0] + w[1] * x[1])).collect();
            assert!(
                margins.iter().all(|&m| m >= 1.0 - 1e-9) && margins.iter().any(|&m| m < 1.0 + 1e-9),
                "seed {seed}"
            );
        }
    }

    #[test]
    fn data_that_no_line_through_the_origin_separates_has_no_maximum_margin_classifier() {
        let points = [([1.0, 0.0], 1.0), ([2.0, 0.0], -1.0)];
        assert!(maximum_margin(&points).is_none());
        let points = [([1.0, 0.0], 1.0), ([-1.0, 0.5], -1.0), ([0.0, 2.0], 1.0)];
        let w = maximum_margin(&points).unwrap();
        assert!(points.iter().all(|&(x, y)| y * (w[0] * x[0] + w[1] * x[1]) >= 1.0 - 1e-9));
    }

    /// The theorem: the weight vector is the maximum-margin one times the logarithm of the
    /// number of steps, up to a bounded rest. So the direction converges, slowly, and the
    /// length grows like the logarithm.
    #[test]
    fn gradient_descent_turns_towards_the_maximum_margin_direction() {
        for seed in 0..12 {
            let points = data(seed);
            let best = maximum_margin(&points).unwrap();
            let weights = descend(&points, largest_rate(&points) / 2.0, &KEPT);
            let apart: Vec<f64> = weights.iter().map(|&w| angle(w, best)).collect();
            // The first step points at least 15 degrees away, by the choice of the data. On the
            // way the direction may pass the maximum-margin one, but in the end it comes closer.
            assert!(
                apart[0] >= TURN && (angle(first_step(&points), best) - apart[0]).abs() < 1e-9,
                "seed {seed}"
            );
            assert!(apart[5] < apart[4] && apart[5] < apart[0] / 2.0, "seed {seed}: {apart:?}");
            // Between a thousand and a hundred thousand steps the logarithm grows by log(100).
            let growth = (norm(weights[5]) - norm(weights[3])) / 100.0_f64.ln();
            assert!(
                (growth / norm(best) - 1.0).abs() < 0.15,
                "seed {seed}: {growth} against {}",
                norm(best)
            );
        }
    }

    #[test]
    fn the_loss_falls_at_the_learning_rate_that_is_used() {
        let points = data(3);
        let loss = |w: [f64; 2]| -> f64 { points.iter().map(|&(x, y)| (-y * (w[0] * x[0] + w[1] * x[1])).exp().ln_1p()).sum() };
        let weights = descend(&points, largest_rate(&points) / 2.0, &[1, 2, 3, 5, 10, 100, 1000]);
        assert!(weights.windows(2).all(|pair| loss(pair[1]) < loss(pair[0])));
    }

    #[test]
    fn the_page_opens_on_a_sample_in_which_every_choice_of_steps_is_closer_than_the_one_before() {
        let points = data(FIRST);
        let best = maximum_margin(&points).unwrap();
        let weights = descend(&points, largest_rate(&points) / 2.0, &KEPT);
        assert!(weights.windows(2).all(|pair| angle(pair[1], best) < angle(pair[0], best)));
    }

    #[test]
    fn the_data_changes_with_the_seed_and_only_with_it() {
        assert_eq!(data(1), data(1));
        assert_ne!(data(1), data(2));
    }
}
