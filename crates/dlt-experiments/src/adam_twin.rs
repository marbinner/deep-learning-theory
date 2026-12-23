//! Narrow networks that repeat a run of Adam on a wide one, and a run of Muon.

use std::thread;

use dlt_figures::rng::Rng;

use crate::narrow_twin::{
    Activation, Factored, Machine, Matrix, Method, RULE, Rule, Run, Start, Task, add, batches, compare, deep_task, difference, dot,
    few_units, largest, new_matrix, perceptron, perceptron_start, pointwise, random_inputs,
};
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "narrow-twin-of-a-run-of-adam",
    title: "Narrow networks that repeat a run of Adam",
    method: "Fully connected networks with two hidden layers of 500, 1000 or 2000 units each, 4 inputs, biases and one \
             output are trained by Adam for 6 steps with 2 new examples each and are then applied to 5 other inputs. \
             The activation is the hyperbolic tangent. The entries of the inputs are independent standard normal \
             numbers, and the label is 1 for the examples 1, 4, 7 and 10 and -0.5 for the others. The output has no \
             bias. The loss of a step is half of the mean squared error on its examples. The decay rates are 0.9 for \
             the mean of the gradients and 0.99 for the mean of their squares, both means are corrected for their start \
             at zero, and the small constant is 1e-8. In each step every weight is multiplied by 0.999 before the step \
             of Adam is added. The learning rate is 0.1 for the weights from the input and the biases, and 0.1 divided \
             by the width for the matrix between the hidden layers and the weights to the output. At the start the \
             weights are independent normal numbers with mean zero. The standard deviation is 1 for the weights from \
             the input, 0.3 for the biases, one divided by the root of the width for the matrix and one divided by the \
             width for the weights to the output. The program records the lists in the products with the matrix and its \
             transpose and all changes of the matrix. It chooses the multipliers of the units of one layer after the \
             other as positive solutions of the equations of the theorem, by moves along solutions of the homogeneous \
             equations that make one multiplier after the other zero. Units on which the lists have their full rank are \
             kept. Then it computes the new matrix from the formula of the lemma. The twin is trained by the same \
             function as the wide network, with the multipliers of the units in all sums, and gets nothing from the run \
             but its start. Its gradients are divided by the multipliers, which is the same as a small constant for \
             each weight that is multiplied by them. In a second run with 1000 units and the ReLU the program keeps 70 \
             random units in each layer, uses only the equations of each pass with itself, and changes the entries of \
             the silent units for the others. In a last run the network with 1000 units in each layer and the ReLU is \
             trained for 6 steps with 2 of 4 examples each, with the labels 1, -1, 0.5 and -0.5, and is applied to 5 \
             other inputs. The matrix between the hidden layers follows Muon with the momentum 0.5, the learning rate \
             0.3 and five Newton-Schulz steps. The other weights follow SGD with the same momentum and a learning rate \
             of 0.3 times the width, or divided by the width for those to the output. In each step all weights are \
             multiplied by 0.999 here too. This twin is an ordinary ReLU network. For a scale, a random network of the \
             size of each twin is trained too, with learning rates for its own width.",
    file: file!(),
    run,
};

const ADAM: Rule = Rule {
    method: Method::Adam,
    rate: 0.1,
    momentum: 0.9,
    decay: 0.001,
};

/// The run of the wide network and the units that its twin keeps, with their weights. The weight of a unit that is left
/// out is zero, and all units have the weight one until those of their type are chosen.
struct Made<'a> {
    machine: &'a Machine,
    run: &'a Run,
    weights: Vec<Vec<f64>>,
    /// Whether an equation is kept only for each pass with itself, and the other ones are solved by the silent units.
    short: bool,
}

impl Made<'_> {
    /// The change of the matrix `m` after some steps, divided by the factor of the start, times a list on units with
    /// weights, or its transpose times such a list.
    fn change(&self, m: usize, step: usize, transposed: bool, list: &[f64], weights: &[f64]) -> Vec<f64> {
        let (start, change) = &self.run.matrices[m].changes[step];
        let weighted = pointwise(list, weights, |a, b| a * b / start);
        if transposed {
            return (0..change.columns()).map(|j| dot(change.column(j), &weighted)).collect();
        }
        let mut result = vec![0.0; change.rows];
        weighted
            .iter()
            .enumerate()
            .for_each(|(j, x)| add(&mut result, *x, change.column(j)));
        result
    }

    /// The products (7) that the matrix `m` of the twin has to give at the start, or its transpose, on all units.
    fn wanted(&self, m: usize, transposed: bool) -> Vec<[Vec<f64>; 2]> {
        let (to, from, _) = &self.machine.start.matrices[m];
        let own = &self.weights[if transposed { *to } else { *from }];
        let recorded = if transposed {
            &self.machine.backward[m]
        } else {
            &self.machine.forward[m]
        };
        let steps = &self.machine.steps[usize::from(transposed)][m];
        let products = recorded.iter().zip(steps).map(|([list, product], &step)| {
            let mut product = product.clone();
            add(&mut product, 1.0, &self.change(m, step, transposed, list, &vec![1.0; list.len()]));
            add(&mut product, -1.0, &self.change(m, step, transposed, list, own));
            [list.clone(), product]
        });
        products.collect()
    }

    /// The equations of the matrix `m` as lists on the units of its result, or on those of its argument.
    fn equations(&self, m: usize, of_result: bool) -> Vec<Vec<f64>> {
        let (to, from, _) = &self.machine.start.matrices[m];
        let other = &self.weights[if of_result { *from } else { *to }];
        // The lists that the wanted products belong to, and those that they are multiplied with.
        let (wanted, partners) = (
            self.wanted(m, !of_result),
            &[&self.machine.forward, &self.machine.backward][usize::from(of_result)][m],
        );
        let steps = &self.machine.steps[usize::from(of_result)][m];
        let mut lists = Vec::new();
        for (r, (partner, &step)) in partners.iter().zip(steps).enumerate() {
            for (s, [list, product]) in wanted.iter().enumerate() {
                if self.short && r != s {
                    continue;
                }
                let mut value = product.clone();
                add(&mut value, 1.0, &self.change(m, step, !of_result, list, other));
                lists.push(pointwise(&value, &partner[0], |a, b| a * b));
            }
        }
        lists
    }

    /// Chooses the units of one type and their weights such that all sums over them and all equations hold. The result
    /// is the number of the equations and of the units that are reserved for the ranks.
    fn choose(&mut self, kind: usize, reserved: usize, rng: &mut Rng) -> usize {
        let count = self.weights[kind].len();
        let sums = self.machine.sums.iter().filter(|s| s.0 == kind).map(|s| s.1.clone());
        let mut lists: Vec<Vec<f64>> = sums.collect();
        let mut held: Vec<usize> = (0..reserved).map(|_| (rng.uniform() * count as f64) as usize % count).collect();
        let mut arguments = reserved;
        for (m, (to, from, _)) in self.machine.start.matrices.iter().enumerate() {
            for (own, of_result) in [(*to, true), (*from, false)] {
                if own != kind {
                    continue;
                }
                lists.extend(self.equations(m, of_result));
                let family = if of_result {
                    &self.machine.backward[m]
                } else {
                    &self.machine.forward[m]
                };
                // The columns are the units here, so the order of the factorization names units of full rank.
                let factored = Factored::new(Matrix::from_fn(family.len(), count, |s, j| family[s][0][j]), 1e-9);
                held.extend(&factored.order[..factored.rank()]);
                arguments += family.len();
            }
        }
        held.sort_unstable();
        held.dedup();
        let values = Matrix::from_fn(count, lists.len(), |j, r| lists[r][j]);
        let kept = few_units(&values, &vec![1.0; count], &held);
        self.weights[kind] = vec![0.0; count];
        kept.into_iter().for_each(|(j, weight)| self.weights[kind][j] = weight);
        lists.len() + arguments
    }

    /// The twin on the chosen units.
    fn twin(&self) -> Start {
        let start = &self.machine.start;
        let kept = |kind: &Vec<f64>| -> Vec<(usize, f64)> { kind.iter().copied().enumerate().filter(|k| k.1 > 0.0).collect() };
        let units: Vec<Vec<(usize, f64)>> = self.weights.iter().map(kept).collect();
        let matrices = start.matrices.iter().enumerate().map(|(m, &(to, from, _))| {
            let (forward, mut backward) = (self.wanted(m, false), self.wanted(m, true));
            for (r, [list, product]) in backward.iter_mut().enumerate().filter(|_| self.short) {
                // The entries at the silent units are free. They are changed such that all equations hold.
                let silent: Vec<(usize, f64)> = units[from].iter().copied().filter(|&(j, _)| forward[r][0][j] == 0.0).collect();
                let part = Matrix::from_fn(silent.len(), forward.len(), |at, s| {
                    silent[at].1.sqrt() * forward[s][0][silent[at].0]
                });
                let missing: Vec<f64> = forward
                    .iter()
                    .map(|[g, f]| {
                        let there: f64 = units[to].iter().map(|&(k, q)| q * list[k] * f[k]).sum();
                        there - units[from].iter().map(|&(j, q)| q * product[j] * g[j]).sum::<f64>()
                    })
                    .collect();
                let change = Factored::new(part, 1e-9).with_products(&missing);
                silent.iter().zip(change).for_each(|(&(j, q), x)| product[j] += x / q.sqrt());
            }
            (to, from, new_matrix(&units[to], &units[from], &forward, &backward))
        });
        let twin = Start {
            weights: units.iter().map(|kind| kind.iter().map(|k| k.1).collect()).collect(),
            units: units.iter().map(|kind| kind.iter().map(|k| k.0).collect()).collect(),
            matrices: matrices.collect(),
            vectors: Vec::new(),
        };
        Start {
            vectors: twin.restricted(&start.vectors),
            ..twin
        }
    }
}

/// Trains the wide network by Adam, makes its twin and trains that by itself.
fn adam(
    name: &str,
    start: &Start,
    random: &dyn Fn(&[usize]) -> Start,
    task: &Task,
    train: fn(&mut Machine, &Task) -> Run,
    reserved: usize,
) -> Vec<Finding> {
    let mut machine = Machine::new(start);
    let wide = train(&mut machine, task);
    let mut made = Made {
        machine: &machine,
        run: &wide,
        weights: start.weights.clone(),
        short: reserved > 0,
    };
    let mut rng = Rng::new(21);
    let bound: usize = (0..start.weights.len()).map(|kind| made.choose(kind, reserved, &mut rng)).sum();
    let twin = made.twin();
    let widths = twin.widths();
    let narrow = train(&mut Machine::new(&twin), task);
    let vectors = twin.vectors.iter().zip(wide.vectors.iter().zip(&narrow.vectors));
    let end = largest(vectors.flat_map(|((kind, _), (old, new))| {
        let old = twin.units[*kind].iter().map(|&j| old[j]);
        old.zip(new).map(|(a, b)| a - b).collect::<Vec<f64>>()
    }));
    let still = Task {
        rule: Rule {
            rate: 0.0,
            decay: 0.0,
            ..task.rule
        },
        ..task.clone()
    };
    let still = train(&mut Machine::new(start), &still);
    let own = Task {
        width: widths[0] as f64,
        ..task.clone()
    };
    let random = train(&mut Machine::new(&random(&widths)), &own);
    let finding = |what: &str, value: f64, expected: Expected| Finding {
        name: format!("{name}: {what}"),
        value,
        expected,
    };
    let units = widths.iter().sum::<usize>() as f64;
    let gap = |run: &Run| difference(&wide.predictions, &run.predictions);
    vec![
        finding("units of the narrow twin in all", units, Expected::AtMost(bound as f64)),
        finding(
            "largest change of a prediction of the wide network by the training",
            gap(&still),
            Expected::AtLeast(0.2),
        ),
        finding(
            "largest difference between the predictions of the wide network and its twin",
            gap(&narrow),
            Expected::AtMost(1e-9),
        ),
        finding(
            "largest difference between the weights at the end of the units of the twin and of the same units of the wide network",
            end,
            Expected::AtMost(1e-9),
        ),
        finding(
            "largest difference between the predictions of the wide network and a random one of the size of the twin",
            gap(&random),
            Expected::AtLeast(0.03),
        ),
    ]
}

fn run() -> Vec<Finding> {
    let task = |width: usize, steps: usize, activation: Activation| Task {
        inputs: random_inputs(2 * steps, 4, 1),
        labels: (0..2 * steps).map(|i| if i % 3 == 0 { 1.0 } else { -0.5 }).collect(),
        batches: batches(steps, 2, 2 * steps),
        rule: ADAM,
        activation,
        ..deep_task(width)
    };
    let deep = |width: usize| {
        let start = perceptron_start(&[width, width], 4, 7);
        let name = format!("two hidden layers of {width} units, hyperbolic tangent");
        let task = task(width, 6, Activation::Tanh);
        adam(&name, &start, &|w| perceptron_start(w, 4, 8), &task, perceptron, 0)
    };
    let relu = || {
        let start = perceptron_start(&[1000, 1000], 4, 7);
        let name = "two hidden layers of 1000 units, ReLU, short list of equations";
        let task = task(1000, 6, Activation::Relu);
        let mut findings = adam(name, &start, &|w| perceptron_start(w, 4, 8), &task, perceptron, 70);
        let task = Task {
            rule: Rule {
                method: Method::Muon,
                ..RULE
            },
            ..deep_task(1000)
        };
        let name = "two hidden layers of 1000 units, ReLU, Muon";
        findings.extend(compare(name, &start, &|w| perceptron_start(w, 4, 8), &task, perceptron));
        findings
    };
    thread::scope(|scope| {
        let mut runs: Vec<_> = [500, 1000, 2000].iter().map(|&width| scope.spawn(move || deep(width))).collect();
        runs.push(scope.spawn(relu));
        runs.into_iter().flat_map(|run| run.join().unwrap_or_default()).collect()
    })
}
