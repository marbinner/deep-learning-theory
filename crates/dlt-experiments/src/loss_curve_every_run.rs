//! Do two different training runs ever have the same loss curve? All runs of the smallest networks,
//! with numbers from a small finite field, are compared with each other.

use dlt_figures::rng::Rng;

use crate::search_by_width::each;
use crate::{Expected, Experiment, Finding};

/// The prime.
const P: usize = 13;
/// The number of time derivatives of the loss that are compared, the loss itself included.
const ORDERS: usize = 16;
const SEED: u64 = 6113;

pub static EXPERIMENT: Experiment = Experiment {
    id: "every-small-run-has-its-own-loss-curve",
    title: "All training runs of the smallest networks have different loss curves",
    method: "All numbers are integers modulo the prime 13. The time derivatives of the loss under gradient flow are \
             polynomials with integer coefficients in the weights, the data and the derivatives of the activation at the \
             inputs of the units, so they make sense there. The activation is a table of its derivatives of the orders 0 \
             to 16 at each of the 13 points, drawn at random. For runs of integers this is the reduction modulo 13 of a \
             polynomial of a high degree whose derivatives at the integers are random and depend on the residue only. \
             The regular runs are listed, up to the symmetries that never change the loss curve, for six shapes: one \
             example with one hidden layer of one or two units, with two or three hidden layers of one unit, and with one \
             hidden unit and two outputs, and two examples with one input and one hidden unit. Regular means the \
             conditions of the theorem: different inputs of all units, no zero among their velocities, the derivatives of \
             the loss in the values of the units, the weights above the first layer, the inner products of inputs and \
             those of the values of a layer below the last hidden one, and inputs of different length. With two \
             outputs the runs whose labels are parallel to the last weights are left out. For each run the \
             loss and its first 15 derivatives in time are computed, and all runs of all shapes are compared. By chance \
             alone a pair would agree with the probability 13⁻¹⁶. The same is done for a random odd activation, where the \
             sign of a unit can be changed together with its weights, and the sign of an input together with its \
             label. There the runs are listed up to these changes too, and the inputs of the units have to differ up to \
             the sign. It is also done for random polynomials of the degrees 3 and 2.",
    file: file!(),
    run,
};

/// The derivatives of the activation at each point, by the order.
type Table = Vec<Vec<u32>>;

fn below(rng: &mut Rng, count: usize) -> u32 {
    (rng.uniform() * count as f64) as u32
}

fn typical(rng: &mut Rng) -> Table {
    (0..P).map(|_| (0..=ORDERS).map(|_| below(rng, P)).collect()).collect()
}

/// A random activation with *φ*(−*z*) = −*φ*(*z*).
fn odd_table(rng: &mut Rng) -> Table {
    let mut table = typical(rng);
    for z in 0..=P / 2 {
        let entries = table[z].iter().enumerate();
        let turned: Vec<u32> = entries.map(|(k, &x)| if k % 2 == 0 { negative(x) } else { x }).collect();
        if z == 0 {
            let pairs = table[0].iter().zip(turned);
            table[0] = pairs.map(|(&x, y)| if x == y { x } else { 0 }).collect();
        } else {
            table[P - z] = turned;
        }
    }
    table
}

/// A random polynomial of a given degree.
fn polynomial(degree: usize, rng: &mut Rng) -> Table {
    let mut coefficients: Vec<u32> = (0..=degree).map(|_| 1 + below(rng, P - 1)).collect();
    let mut table = vec![vec![0; ORDERS + 1]; P];
    for order in 0..=degree {
        for (z, row) in table.iter_mut().enumerate() {
            let value = coefficients.iter().rev().fold(0, |sum, &c| (sum * z as u32 + c) % P as u32);
            row[order] = value;
        }
        let slopes = coefficients.iter().enumerate().skip(1);
        coefficients = slopes.map(|(k, &c)| k as u32 * c % P as u32).collect();
    }
    table
}

fn negative(x: u32) -> u32 {
    (P as u32 - x) % P as u32
}

/// The derivatives in time of one quantity.
type Path = [u32; ORDERS + 1];

struct Calculus {
    binomial: [[u32; ORDERS + 1]; ORDERS + 1],
    table: Table,
}

impl Calculus {
    fn new(table: Table) -> Self {
        let mut binomial = [[0; ORDERS + 1]; ORDERS + 1];
        for n in 0..=ORDERS {
            binomial[n][0] = 1;
            for k in 1..=n {
                binomial[n][k] = (binomial[n - 1][k - 1] + binomial[n - 1][k]) % P as u32;
            }
        }
        Calculus { binomial, table }
    }

    /// The derivative of order `k` of a product.
    fn product(&self, x: &Path, y: &Path, k: usize) -> u32 {
        let row = &self.binomial[k];
        (0..=k).map(|i| row[i] * x[i] * y[k - i]).sum::<u32>() % P as u32
    }
}

/// A unit on one example: its input and the derivatives of the activation along its path.
struct Unit {
    input: Path,
    along: Vec<Path>,
}

impl Unit {
    fn new(input: u32, calculus: &Calculus) -> Self {
        let mut unit = Unit {
            input: [0; ORDERS + 1],
            along: vec![[0; ORDERS + 1]; ORDERS + 1],
        };
        unit.input[0] = input;
        for (path, value) in unit.along.iter_mut().zip(&calculus.table[input as usize]) {
            path[0] = *value;
        }
        unit
    }

    /// The derivatives of order `k` of the activation and its derivatives, once those of the input are known.
    fn advance(&mut self, k: usize, calculus: &Calculus) {
        for order in 0..=ORDERS - k {
            let row = &calculus.binomial[k - 1];
            let next = &self.along[order + 1];
            let sum: u32 = (0..k).map(|i| row[i] * next[i] * self.input[k - i]).sum();
            self.along[order][k] = sum % P as u32;
        }
    }
}

/// A training run.
struct Start {
    /// The inputs of the first layer, by unit and example.
    first: Vec<Vec<u32>>,
    /// The inner products of the inputs.
    gram: Vec<Vec<u32>>,
    /// The matrices between the hidden layers.
    middle: Vec<Vec<Vec<u32>>>,
    /// The last matrix, by output and unit.
    last: Vec<Vec<u32>>,
    /// The labels, by output and example.
    labels: Vec<Vec<u32>>,
}

fn paths(rows: &[Vec<u32>]) -> Vec<Vec<Path>> {
    let path = |&value: &u32| {
        let mut path = [0; ORDERS + 1];
        path[0] = value;
        path
    };
    rows.iter().map(|row| row.iter().map(path).collect()).collect()
}

fn reduced(terms: impl Iterator<Item = u32>) -> u32 {
    terms.sum::<u32>() % P as u32
}

/// Twice the loss and its derivatives in time, or nothing if the run is not regular.
fn curve(start: &Start, odd: bool, calculus: &Calculus) -> Option<[u32; ORDERS]> {
    let examples = start.gram.len();
    let units = |inputs: &[Vec<u32>]| -> Vec<Vec<Unit>> {
        let layer = inputs.iter();
        layer.map(|row| row.iter().map(|&z| Unit::new(z, calculus)).collect()).collect()
    };
    let mut layers = vec![units(&start.first)];
    for matrix in &start.middle {
        let lower = layers.last().expect("a layer");
        let input = |row: &Vec<u32>, i: usize| reduced(row.iter().zip(lower).map(|(w, unit)| w * unit[i].along[0][0]));
        let inputs: Vec<Vec<u32>> = matrix.iter().map(|row| (0..examples).map(|i| input(row, i)).collect()).collect();
        layers.push(units(&inputs));
    }
    let hidden = layers.len();
    let mut seen = [false; P];
    let point = |unit: &Unit| {
        let z = unit.input[0] as usize;
        if odd { z.min((P - z) % P) } else { z }
    };
    let mut points = layers.iter().flatten().flatten().map(point);
    if points.any(|z| std::mem::replace(&mut seen[z], true)) || (odd && seen[0]) || !regular(start, &layers) {
        return None;
    }
    let mut middle: Vec<_> = start.middle.iter().map(|matrix| paths(matrix)).collect();
    let mut last = paths(&start.last);
    let mut errors = vec![vec![[0; ORDERS + 1]; examples]; last.len()];
    let mut losses = [0; ORDERS];
    // The derivatives of the loss in the values and in the inputs of the units.
    let blank = |layer: &Vec<Vec<Unit>>| vec![vec![[0; ORDERS + 1]; examples]; layer.len()];
    let mut values: Vec<Vec<Vec<Path>>> = layers.iter().map(blank).collect();
    let mut pulls = values.clone();
    for k in 0..ORDERS {
        let product = |x: &Path, y: &Path| calculus.product(x, y, k);
        for (o, row) in errors.iter_mut().enumerate() {
            for (i, error) in row.iter_mut().enumerate() {
                let top = last[o].iter().zip(&layers[hidden - 1]);
                let label = if k == 0 { negative(start.labels[o][i]) } else { 0 };
                error[k] = reduced(top.map(|(a, unit)| product(a, &unit[i].along[0])).chain([label]));
            }
        }
        losses[k] = reduced(errors.iter().flatten().map(|error| product(error, error)));
        for l in (0..hidden).rev() {
            for j in 0..layers[l].len() {
                for i in 0..examples {
                    let value = if l + 1 == hidden {
                        reduced(last.iter().zip(&errors).map(|(a, error)| product(&a[j], &error[i])))
                    } else {
                        let upper = middle[l].iter().zip(&pulls[l + 1]);
                        reduced(upper.map(|(row, pull)| product(&row[j], &pull[i])))
                    };
                    if k == 0 && value == 0 {
                        return None;
                    }
                    values[l][j][i][k] = value;
                    pulls[l][j][i][k] = product(&values[l][j][i], &layers[l][j][i].along[1]);
                }
            }
        }
        let step = |pull: &[Path], unit: &[Unit]| {
            let pairs = pull.iter().zip(unit);
            negative(reduced(pairs.map(|(q, unit)| product(q, &unit.along[0]))))
        };
        for (l, matrix) in middle.iter_mut().enumerate() {
            for (row, pull) in matrix.iter_mut().zip(&pulls[l + 1]) {
                for (w, unit) in row.iter_mut().zip(&layers[l]) {
                    w[k + 1] = step(pull, unit);
                }
            }
        }
        for (row, error) in last.iter_mut().zip(&errors) {
            for (a, unit) in row.iter_mut().zip(&layers[hidden - 1]) {
                a[k + 1] = step(error, unit);
            }
        }
        for l in 0..hidden {
            let (lower, upper) = layers.split_at_mut(l);
            for (j, unit) in upper[0].iter_mut().enumerate() {
                for (i, unit) in unit.iter_mut().enumerate() {
                    let next = if l == 0 {
                        negative(reduced((0..examples).map(|e| pulls[0][j][e][k] * start.gram[e][i])))
                    } else {
                        let row = middle[l - 1][j].iter().zip(&lower[l - 1]);
                        reduced(row.map(|(w, unit)| calculus.product(w, &unit[i].along[0], k + 1)))
                    };
                    if k == 0 && next == 0 {
                        return None;
                    }
                    unit.input[k + 1] = next;
                    unit.advance(k + 1, calculus);
                }
            }
        }
    }
    Some(losses)
}

/// The conditions of the theorem on the weights above the first layer and on the inner products.
fn regular(start: &Start, layers: &[Vec<Vec<Unit>>]) -> bool {
    let gram = &start.gram;
    let value = |unit: &[Unit], i: usize| unit[i].along[0][0];
    let inner = |layer: &[Vec<Unit>], i, e| reduced(layer.iter().map(|unit| value(unit, i) * value(unit, e)));
    let below_last = &layers[..layers.len() - 1];
    let mut pairs = (0..gram.len()).flat_map(|i| (0..=i).map(move |e| (i, e)));
    pairs.all(|(i, e)| {
        let lengths = i == e || gram[i][i] != gram[e][e];
        gram[i][e] != 0 && lengths && below_last.iter().all(|layer| inner(layer, i, e) != 0)
    }) && start.middle.iter().flatten().flatten().all(|&w| w != 0)
}

/// The number of free entries of each shape: one hidden unit, two hidden units, two and three layers of one
/// hidden unit, one hidden unit and two outputs, and one hidden unit and two examples.
const SHAPES: [u32; 6] = [4, 6, 5, 6, 6, 6];

fn place(a: [u32; 2], y: [u32; 2]) -> usize {
    [a[1], y[0], y[1]].iter().fold(a[0] as usize, |sum, &x| sum * P + x as usize)
}

/// Marks the pairs of vectors with two entries that are the first with their inner products.
fn first_with_products() -> Vec<bool> {
    let mut seen = vec![false; P * P * P];
    let mut first = Vec::new();
    for number in 0..P.pow(4) {
        let [a, b, c, d] = [P.pow(3), P.pow(2), P, 1].map(|unit| number / unit % P);
        let products = [a * a + b * b, a * c + b * d, c * c + d * d];
        let at = products.iter().fold(0, |sum, x| sum * P + x % P);
        first.push(!std::mem::replace(&mut seen[at], true));
    }
    first
}

/// The run with a given number, or nothing if a symmetry carries it to one that is already listed. If the
/// activation is odd, a unit can change its sign, and so can an example.
fn listed(shape: usize, number: u64, odd: bool, planes: &[bool]) -> Option<Start> {
    let mut rest = number as usize;
    let mut next = || {
        let digit = rest % P;
        rest /= P;
        digit as u32
    };
    let half = |x: u32| (1..=P as u32 / 2).contains(&x);
    let kept = |start: Start, new: bool| new.then_some(start);
    let single = |z: Vec<u32>, gram: u32, middle: &[u32], last: Vec<Vec<u32>>, labels: Vec<Vec<u32>>| Start {
        first: z.into_iter().map(|z| vec![z]).collect(),
        gram: vec![vec![gram]],
        middle: middle.iter().map(|&w| vec![vec![w]]).collect(),
        last,
        labels,
    };
    match shape {
        0 | 2 | 3 => {
            let (z, gram, a, y) = (next(), next(), next(), next());
            let middle: Vec<u32> = (0..[0, 0, 1, 2][shape]).map(|_| next()).collect();
            let new = half(a) && (!odd || half(z) && middle.iter().all(|&w| half(w)));
            kept(single(vec![z], gram, &middle, vec![vec![a]], vec![vec![y]]), new)
        }
        1 => {
            let (z, other, gram, a, b, y) = (next(), next(), next(), next(), next(), next());
            let new = z < other && half(a) && (!odd || half(z) && half(other));
            kept(single(vec![z, other], gram, &[], vec![vec![a, b]], vec![vec![y]]), new)
        }
        4 => {
            // The curve depends on the last weights and the labels through their inner products only. Two
            // vectors that are not parallel are listed if they are the first with their inner products.
            let (z, gram, a, y) = (next(), next(), [next(), next()], [next(), next()]);
            let independent = a[0] * y[1] % P as u32 != a[1] * y[0] % P as u32;
            let new = independent && planes[place(a, y)] && (!odd || half(z));
            kept(
                single(vec![z], gram, &[], a.map(|a| vec![a]).into(), y.map(|y| vec![y]).into()),
                new,
            )
        }
        _ => {
            let (w, x, a, y) = (next(), [next(), next()], next(), [next(), next()]);
            let times = |a: u32, b: u32| a * b % P as u32;
            let new = half(w) && half(a) && times(x[0], x[0]) < times(x[1], x[1]) && (!odd || half(x[0]) && half(x[1]));
            let start = Start {
                first: vec![x.map(|x| times(w, x)).into()],
                gram: x.map(|one| x.map(|other| times(one, other)).into()).into(),
                middle: Vec::new(),
                last: vec![vec![a]],
                labels: vec![y.into()],
            };
            kept(start, new)
        }
    }
}

/// How many regular runs there are, up to the symmetries, and how many of them have the loss curve of
/// another one.
fn compared(table: Table, odd: bool) -> (usize, usize) {
    let calculus = Calculus::new(table);
    let planes = first_with_products();
    let mut curves: Vec<[u32; ORDERS]> = Vec::new();
    for (shape, &entries) in SHAPES.iter().enumerate() {
        let blocks = P as u64 * P as u64;
        let size = (P as u64).pow(entries) / blocks;
        let found = each(blocks, |block| {
            let runs = (block * size..(block + 1) * size).filter_map(|number| listed(shape, number, odd, &planes));
            runs.filter_map(|start| curve(&start, odd, &calculus)).collect::<Vec<_>>()
        });
        curves.extend(found.into_iter().flatten());
    }
    curves.sort_unstable();
    let same = |at: usize| (at > 0 && curves[at - 1] == curves[at]) || curves.get(at + 1) == Some(&curves[at]);
    (curves.len(), (0..curves.len()).filter(|&at| same(at)).count())
}

fn run() -> Vec<Finding> {
    let mut found = Vec::new();
    let mut exactly = |name: String, value: usize, expected: usize| {
        found.push(Finding {
            name,
            value: value as f64,
            expected: Expected::Near {
                value: expected as f64,
                within: 0.0,
            },
        });
    };
    let new = |seed| Rng::new(SEED + seed);
    let cases = [
        ("random activation", typical(&mut new(0)), false, 1_555_272, 0),
        ("random odd activation", odd_table(&mut new(0)), true, 417_024, 0),
        ("random polynomial of degree 3", polynomial(3, &mut new(3)), false, 1_555_416, 0),
        (
            "random polynomial of degree 2",
            polynomial(2, &mut new(2)),
            false,
            2_032_344,
            1_582_416,
        ),
    ];
    for (name, table, odd, all, sharing) in cases {
        let (runs, shared) = compared(table, odd);
        exactly(format!("{name}: regular runs of the six shapes, up to the symmetries"), runs, all);
        exactly(format!("{name}: runs with the same loss curve as another one"), shared, sharing);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Start {
        Start {
            first: vec![vec![1, 2], vec![3, 4]],
            gram: vec![vec![1, 2], vec![2, 5]],
            middle: vec![vec![vec![1, 2], vec![5, 3]]],
            last: vec![vec![4, 6]],
            labels: vec![vec![7, 1]],
        }
    }

    #[test]
    fn the_order_of_units_and_examples_does_not_matter() {
        // An activation without a rule could make this run irregular, so several are tried.
        let mut compared = 0;
        for seed in 0..400 {
            let calculus = Calculus::new(typical(&mut Rng::new(seed)));
            let mut other = example();
            other.first = vec![vec![4, 3], vec![2, 1]];
            other.gram = vec![vec![5, 2], vec![2, 1]];
            other.middle = vec![vec![vec![2, 1], vec![3, 5]]];
            other.labels = vec![vec![1, 7]];
            let curves = [example(), other].map(|start| curve(&start, false, &calculus));
            assert_eq!(curves[0], curves[1]);
            compared += usize::from(curves[0].is_some());
        }
        assert!(compared > 0);
    }

    #[test]
    fn a_product_rule() {
        let calculus = Calculus::new(typical(&mut Rng::new(1)));
        let mut line = [0; ORDERS + 1];
        (line[0], line[1]) = (3, 2);
        // The square of 3 + 2t has the derivatives 9, 12 and 8.
        assert_eq!([0, 1, 2, 3].map(|k| calculus.product(&line, &line, k)), [9, 12, 8, 0]);
    }
}
