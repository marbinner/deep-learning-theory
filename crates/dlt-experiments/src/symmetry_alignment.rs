//! How the weights of a small attention-only transformer come to respect a symmetry of its
//! task: by growing inside the set of symmetric weights, by weight decay from a small start, or
//! not at all under minibatch noise.

use dlt_figures::rng::Rng;

use crate::small_transformer::{Sequence, Training, add, norm};
use crate::{Expected, Experiment, Finding};

const SEED: u64 = 2607;
/// How many random starts an average is over.
const STARTS: u64 = 6;
/// The training time without weight decay.
const TIME: f64 = 200.0;

pub static EXPERIMENT: Experiment = Experiment {
    id: "symmetry-alignment",
    title: "Weights of a small transformer inside and outside the set that the symmetry of its tokens fixes",
    method: "A transformer of two attention layers and nothing else. The score of a query and a key is a bilinear form \
             with one trained matrix, a causal softmax follows, and a head writes the weighted mean of what it reads, \
             unchanged, into a space of its own. A trained linear map reads the logits at the last position. The five \
             tokens have centred one-hot embeddings and the five positions one-hot embeddings. A sequence is two pairs of \
             four different tokens and then the first token of one of the pairs, and the label is its partner. The loss \
             is the mean cross-entropy over all 240 sequences. It does not change when the weights are changed as if the \
             tokens had other names. With one head in each layer the weights have 549 dimensions, and those that no \
             renaming changes form a linear set of 134 dimensions. Weights that only read or write the sum of all tokens \
             have no effect, are not counted and are held at zero. The gradient flow is integrated by the third-order \
             method of Bogacki and Shampine, with an estimated error of at most 10⁻⁵ in every weight and step. The starts \
             are independent normal weights with the standard deviation *s*, and an average is a root mean square over \
             six starts, drawn anew for every *s*. The least and the largest curvature are eigenvalues of the Hessian \
             among the directions across the set or \
             along it, by 60 steps of the method of Lanczos on central differences of the gradient. Weight decay *λ* adds \
             *λ*/2 times the squared norm of the weights to the loss. With it, two starts have *s* = 0.01 and two have \
             *s* = 0.1. The second of these two was chosen because it does not end on the set: of the first 28 starts \
             drawn with *s* = 0.1 it is the only one that is still away from the set at time 2500. Stochastic gradient descent starts at zero, draws \
             eight sequences with replacement in every step and takes 200/*η* steps with the learning rate *η*; its \
             averages are root mean squares over four runs. With two heads in each layer the heads of the second layer \
             can be exchanged, and the distance from equal heads is half the difference between the weights and those \
             with the two heads exchanged.",
    file: file!(),
    run,
};

fn root_mean_square(values: &[f64]) -> f64 {
    norm(values) / (values.len() as f64).sqrt()
}

/// The length of the weights outside the symmetric set after `steps` of stochastic gradient
/// descent from zero, and the length of all of them.
fn noisy(training: &Training, rate: f64, seed: u64) -> (f64, f64) {
    let model = training.model;
    let mut rng = Rng::new(seed);
    let mut weights = vec![0.0; model.places().2];
    for _ in 0..(TIME / rate).round() as usize {
        let batch: Vec<&Sequence> = (0..8)
            .map(|_| &training.sequences[(rng.uniform() * training.sequences.len() as f64) as usize])
            .collect();
        let mut slope = vec![0.0; weights.len()];
        model.loss(&weights, &batch, &mut slope);
        model.centre(&mut slope);
        add(&mut weights, -rate, &slope);
    }
    (norm(&model.outside(&weights)), norm(&weights))
}

fn run() -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut find = |name: &str, value: f64, expected: Expected| {
        findings.push(Finding {
            name: name.to_string(),
            value,
            expected,
        });
    };
    let near = |value: f64, within: f64| Expected::Near { value, within };
    let least = |values: &[f64]| values.iter().copied().fold(f64::INFINITY, f64::min);
    let largest = |values: &[f64]| values.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    // One head in each layer, no weight decay.
    let free = Training::new(1, 0.0);
    let model = free.model;
    let zero = vec![0.0; model.places().2];
    let away = |weights: &[f64]| norm(&model.outside(weights));
    let start = |number: u64, scale: f64| model.gaussian(&mut Rng::new(SEED + number), scale);
    let (mut before, mut small, mut learned) = (Vec::new(), Vec::new(), Vec::new());
    for (place, scale) in [0.1, 0.01, 0.001].into_iter().enumerate() {
        let (mut shares, mut middle, mut growths, mut losses) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for run in 0..STARTS {
            let first = start(100 * place as u64 + run, scale);
            let half = free.flow(&first, 0.5 * TIME);
            let end = free.flow(&half, 0.5 * TIME);
            before.push(away(&first) / norm(&first));
            shares.push(away(&end) / norm(&end));
            middle.push(away(&half) / away(&first));
            growths.push(away(&end) / away(&first));
            losses.push(free.slope(&end).0);
        }
        let name = |what: &str| format!("One head, *s* = {scale}, time 200: {what}");
        if place == 0 {
            let share = "share of the weights outside the symmetric set";
            find(&name(&format!("smallest {share}")), least(&shares), near(0.20, 0.005));
            find(&name(&format!("largest {share}")), largest(&shares), near(0.50, 0.005));
            find(&name("smallest loss"), least(&losses), near(0.035, 0.001));
            find(&name("largest loss"), largest(&losses), near(0.59, 0.005));
            find(
                &name("distance to the symmetric set over its value at the start, smallest"),
                least(&growths),
                Expected::AtLeast(1.3),
            );
        } else {
            let share = [0.024, 0.0024][place - 1];
            find(
                &name("share of the weights outside the symmetric set"),
                root_mean_square(&shares),
                near(share, 0.02 * share),
            );
            find(
                &format!("One head, *s* = {scale}, time 100: distance to the symmetric set over its value at the start"),
                root_mean_square(&middle),
                near(1.6, 0.05),
            );
            find(
                &name("distance to the symmetric set over its value at the start"),
                root_mean_square(&growths),
                near(1.5, 0.05),
            );
            small.extend(growths);
            learned.extend(losses);
        }
    }
    find(
        "One head, start: share of the weights outside the symmetric set",
        root_mean_square(&before),
        near(0.87, 0.005),
    );
    find(
        "One head, time 200: distance to the symmetric set over its value at the start, the smallest of the 12 starts \
         with *s* = 0.01 or 0.001",
        least(&small),
        Expected::AtLeast(1.15),
    );
    find(
        "One head, time 200: loss, the largest of the same 12 starts",
        largest(&learned),
        near(0.044, 0.001),
    );
    let across = |training: &Training, at: &[f64]| training.curvatures(at, |w| model.outside(w));
    for (time, value) in [(0.0, -0.0353), (75.0, -0.0228), (200.0, -0.00058)] {
        let (low, high) = across(&free, &free.flow(&zero, time));
        let name = |which: &str| format!("Flow from zero, time {time}: {which} curvature across the symmetric set");
        find(&name("least"), low, near(value, 0.02 * f64::abs(value)));
        find(&name("largest"), high, Expected::AtLeast(0.03));
    }

    // Weight decay.
    let decay = Training::new(1, 0.01);
    let end = decay.flow(&zero, 2500.0);
    find(
        "Weight decay 0.01, end of the flow from zero: least curvature across the symmetric set",
        across(&decay, &end).0,
        near(0.00663, 0.00005),
    );
    find(
        "Weight decay 0.01, end of the flow from zero: least curvature along the symmetric set",
        decay.curvatures(&end, |w| model.symmetric(w)).0,
        near(0.00638, 0.00005),
    );
    // The start number 23 with the larger weights is the one of the first 28 that stays away.
    let runs = [(100, 0.01), (101, 0.01), (0, 0.1), (23, 0.1)];
    let ends: Vec<Vec<f64>> = runs
        .iter()
        .map(|&(number, scale)| decay.flow(&start(number, scale), 2500.0))
        .collect();
    let (mut left, mut gap): (f64, f64) = (0.0, 0.0);
    for other in &ends[..3] {
        left = left.max(away(other));
        let mut other = other.clone();
        add(&mut other, -1.0, &end);
        gap = gap.max(norm(&other));
    }
    find(
        "Weight decay 0.01, time 2500, two starts with *s* = 0.01 and one with 0.1: largest distance to the symmetric set",
        left,
        Expected::AtMost(1e-5),
    );
    find(
        "The same three starts: largest distance to the end of the flow from zero",
        gap,
        Expected::AtMost(1e-3),
    );
    find(
        "Weight decay 0.01, time 2500, a chosen start with *s* = 0.1: distance to the symmetric set",
        away(&ends[3]),
        near(5.2, 0.1),
    );
    find("The same start: loss without the penalty", free.slope(&ends[3]).0, near(0.80, 0.01));
    find(
        "End of the flow from zero with weight decay 0.01: loss without the penalty",
        free.slope(&end).0,
        near(0.164, 0.001),
    );

    // Batches of eight sequences.
    let (mut lengths, mut shares) = (Vec::new(), Vec::new());
    for rate in [0.4, 0.1] {
        let runs: Vec<(f64, f64)> = (0..4).map(|run| noisy(&free, rate, SEED + run)).collect();
        lengths.push(root_mean_square(&runs.iter().map(|run| run.0).collect::<Vec<_>>()));
        shares.push(root_mean_square(&runs.iter().map(|run| run.0 / run.1).collect::<Vec<_>>()));
    }
    find(
        "Batches of eight, *η* = 0.4: distance to the symmetric set",
        lengths[0],
        near(0.76, 0.04),
    );
    find(
        "Batches of eight, *η* = 0.4: share of the weights outside the symmetric set",
        shares[0],
        near(0.06, 0.01),
    );
    find(
        "Batches of eight: distance for *η* = 0.4 over that for *η* = 0.1",
        lengths[0] / lengths[1],
        near(2.1, 0.1),
    );

    // Two heads in each layer.
    let two = Training::new(2, 0.0);
    let mut growths = [Vec::new(), Vec::new(), Vec::new()];
    for run in 0..STARTS {
        let first = two.model.gaussian(&mut Rng::new(SEED + 300 + run), 0.001);
        let end = two.flow(&first, TIME);
        growths[0].push(norm(&two.model.outside(&end)) / norm(&two.model.outside(&first)));
        for layer in [1, 2] {
            growths[layer].push(norm(&two.model.separation(&end, layer)) / norm(&two.model.separation(&first, layer)));
        }
    }
    let name = |what: &str| format!("Two heads, *s* = 0.001, time 200: distance {what} over its value at the start");
    find(&name("to the token symmetry"), root_mean_square(&growths[0]), near(1.7, 0.1));
    find(
        &name("from equal heads in the first layer"),
        root_mean_square(&growths[1]),
        near(1.7, 0.1),
    );
    find(
        &name("from equal heads in the second layer"),
        root_mean_square(&growths[2]),
        near(12.7, 0.5),
    );
    find(
        &name("from equal heads in the second layer, smallest,"),
        least(&growths[2]),
        near(1.7, 0.1),
    );
    find(
        &name("from equal heads in the second layer, largest,"),
        largest(&growths[2]),
        near(25.0, 0.5),
    );
    findings
}
