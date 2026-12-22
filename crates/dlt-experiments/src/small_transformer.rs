//! A small attention-only transformer on a task that does not change when its tokens get other
//! names, with its exact gradient and the flow along it. The experiments on symmetries of the
//! weights use it.

use dlt_figures::rng::Rng;

/// The number of tokens.
pub(crate) const TOKENS: usize = 5;
/// The length of a sequence: two pairs and a query.
pub(crate) const LENGTH: usize = 5;
/// The length of an embedding: a token and a position, each one-hot.
pub(crate) const WIDTH: usize = TOKENS + LENGTH;
const SEED: u64 = 1;

/// Two pairs of tokens and the first token of one of them. The label is its partner.
pub(crate) struct Sequence {
    pub(crate) tokens: [usize; LENGTH],
    pub(crate) label: usize,
}

/// All sequences with four different tokens, each as likely as the others.
pub(crate) fn sequences() -> Vec<Sequence> {
    let mut all = Vec::new();
    for code in 0..TOKENS.pow(4) {
        let four: Vec<usize> = (0..4).map(|place| code / TOKENS.pow(place) % TOKENS).collect();
        if (0..4).any(|i| four[..i].contains(&four[i])) {
            continue;
        }
        for pair in 0..2 {
            all.push(Sequence {
                tokens: [four[0], four[1], four[2], four[3], four[2 * pair]],
                label: four[2 * pair + 1],
            });
        }
    }
    all
}

pub(crate) fn softmax(scores: &mut [f64]) {
    let top = scores.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    scores.iter_mut().for_each(|s| *s = (*s - top).exp());
    let sum: f64 = scores.iter().sum();
    scores.iter_mut().for_each(|s| *s /= sum);
}

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub(crate) fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

/// Adds `scale * from` to `to`.
pub(crate) fn add(to: &mut [f64], scale: f64, from: &[f64]) {
    for (t, f) in to.iter_mut().zip(from) {
        *t += scale * f;
    }
}

/// The most heads in a layer.
const MOST_HEADS: usize = 2;
/// The most numbers that the second layer reads.
const WIDEST: usize = (1 + MOST_HEADS) * WIDTH;

/// How many tokens or positions there are.
fn size(tokens: bool) -> usize {
    if tokens { TOKENS } else { LENGTH }
}

/// A transformer of two attention layers with `heads` heads in each. A head writes what it reads
/// into a space of its own, so that the first layer reads `WIDTH` numbers, the second
/// `second()`, and the output map `out()`. The weights are a list: the key-query matrices of the
/// first layer, those of the second, and the output map, each row by row.
#[derive(Clone, Copy)]
pub(crate) struct Transformer {
    pub(crate) heads: usize,
}

impl Transformer {
    pub(crate) fn second(self) -> usize {
        (1 + self.heads) * WIDTH
    }

    pub(crate) fn out(self) -> usize {
        (1 + self.heads) * self.second()
    }

    /// Where the matrices of the second layer and the output map begin, and the number of weights.
    pub(crate) fn places(self) -> (usize, usize, usize) {
        let second = self.heads * WIDTH * WIDTH;
        let output = second + self.heads * self.second() * self.second();
        (second, output, output + TOKENS * self.out())
    }

    /// The mean cross-entropy over the sequences, whose gradient is added to `slope`.
    pub(crate) fn loss(self, weights: &[f64], batch: &[&Sequence], slope: &mut [f64]) -> f64 {
        let (wide, out) = (self.second(), self.out());
        let (second_at, output_at, _) = self.places();
        let (first, rest) = weights.split_at(second_at);
        let (second, output) = rest.split_at(output_at - second_at);
        let (first_slope, rest_slope) = slope.split_at_mut(second_at);
        let (second_slope, output_slope) = rest_slope.split_at_mut(output_at - second_at);
        let share = 1.0 / batch.len() as f64;
        let mut total = 0.0;
        for sequence in batch {
            // The two entries of each embedding that are one.
            let ones = |i: usize| [sequence.tokens[i], TOKENS + i];
            let mut read = [[0.0; WIDEST]; LENGTH];
            let mut look = [[[0.0; LENGTH]; LENGTH]; MOST_HEADS];
            for i in 0..LENGTH {
                for a in ones(i) {
                    read[i][a] = 1.0;
                }
                for (head, look) in look[..self.heads].iter_mut().enumerate() {
                    let matrix = &first[head * WIDTH * WIDTH..];
                    let seen = &mut look[i][..=i];
                    for (j, score) in seen.iter_mut().enumerate() {
                        for a in ones(i) {
                            for b in ones(j) {
                                *score += matrix[a * WIDTH + b];
                            }
                        }
                    }
                    softmax(seen);
                    for (j, weight) in seen.iter().enumerate() {
                        for a in ones(j) {
                            read[i][(1 + head) * WIDTH + a] += weight;
                        }
                    }
                }
            }
            // The second layer matters at the last position only.
            let query = read[LENGTH - 1];
            let used: Vec<usize> = (0..wide).filter(|a| query[*a] != 0.0).collect();
            let mut last = [0.0; (1 + MOST_HEADS) * WIDEST];
            last[..wide].copy_from_slice(&query[..wide]);
            let mut keys = [[0.0; WIDEST]; MOST_HEADS];
            let mut weight = [[0.0; LENGTH]; MOST_HEADS];
            for head in 0..self.heads {
                let matrix = &second[head * wide * wide..];
                for a in &used {
                    add(&mut keys[head], query[*a], &matrix[a * wide..(a + 1) * wide]);
                }
                for (w, r) in weight[head].iter_mut().zip(&read) {
                    *w = dot(&keys[head][..wide], &r[..wide]);
                }
                softmax(&mut weight[head]);
                for (w, r) in weight[head].iter().zip(&read) {
                    add(&mut last[(1 + head) * wide..(2 + head) * wide], *w, r);
                }
            }
            let mut chance = [0.0; TOKENS];
            for (token, c) in chance.iter_mut().enumerate() {
                *c = dot(&output[token * out..(token + 1) * out], &last);
            }
            softmax(&mut chance);
            total -= share * chance[sequence.label].ln();

            // Backwards.
            chance[sequence.label] -= 1.0;
            let mut back = [0.0; (1 + MOST_HEADS) * WIDEST];
            for (token, c) in chance.iter().enumerate() {
                add(&mut output_slope[token * out..(token + 1) * out], share * c, &last);
                add(&mut back, share * c, &output[token * out..(token + 1) * out]);
            }
            let mut read_back = [[0.0; WIDEST]; LENGTH];
            add(&mut read_back[LENGTH - 1], 1.0, &back[..wide]);
            for head in 0..self.heads {
                let written = &back[(1 + head) * wide..(2 + head) * wide];
                let gains = read.map(|r| dot(written, &r));
                let mean = dot(&gains, &weight[head]);
                let mut pushed = [0.0; WIDEST];
                for j in 0..LENGTH {
                    let push = weight[head][j] * (gains[j] - mean);
                    add(&mut pushed, push, &read[j]);
                    add(&mut read_back[j], weight[head][j], written);
                    add(&mut read_back[j], push, &keys[head]);
                }
                // What the first layer wrote is the part of the query that the weights change.
                let place = |a: usize| head * wide * wide + a * wide..head * wide * wide + (a + 1) * wide;
                for a in WIDTH..wide {
                    read_back[LENGTH - 1][a] += dot(&second[place(a)], &pushed);
                }
                for a in &used {
                    add(&mut second_slope[place(*a)], query[*a], &pushed);
                }
            }
            for i in 0..LENGTH {
                for (head, look) in look[..self.heads].iter().enumerate() {
                    let written = &read_back[i][(1 + head) * WIDTH..(2 + head) * WIDTH];
                    let gain = |j: usize| ones(j).iter().map(|a| written[*a]).sum::<f64>();
                    let seen = &look[i][..=i];
                    let mean: f64 = seen.iter().enumerate().map(|(j, weight)| weight * gain(j)).sum();
                    for (j, weight) in seen.iter().enumerate() {
                        let push = weight * (gain(j) - mean);
                        for a in ones(i) {
                            for b in ones(j) {
                                first_slope[head * WIDTH * WIDTH + a * WIDTH + b] += push;
                            }
                        }
                    }
                }
            }
        }
        total
    }

    /// The blocks of the weights that map one one-hot space to another: where each begins, the
    /// distance between its rows, and whether its rows and its columns are tokens or positions.
    pub(crate) fn blocks(self) -> Vec<(usize, usize, bool, bool)> {
        let (wide, out) = (self.second(), self.out());
        let (second_at, output_at, _) = self.places();
        let copies = 1 + self.heads;
        let mut all = Vec::new();
        for (row, column) in [(true, true), (true, false), (false, true), (false, false)] {
            let place = |tokens: bool| if tokens { 0 } else { TOKENS };
            for head in 0..self.heads {
                all.push((head * WIDTH * WIDTH + place(row) * WIDTH + place(column), WIDTH, row, column));
                for copy in 0..copies * copies {
                    let down = copy / copies * WIDTH + place(row);
                    let across = copy % copies * WIDTH + place(column);
                    all.push((second_at + head * wide * wide + down * wide + across, wide, row, column));
                }
            }
            if row {
                for copy in 0..copies * copies {
                    all.push((output_at + copy * WIDTH + place(column), out, true, column));
                }
            }
        }
        all
    }

    /// Takes out the part of the weights that reads or writes the sum of all tokens. The
    /// embeddings of the tokens are centred, so this part does nothing.
    pub(crate) fn centre(self, weights: &mut [f64]) {
        for (start, step, row_tokens, column_tokens) in self.blocks() {
            let (rows, columns) = (size(row_tokens), size(column_tokens));
            if row_tokens {
                for c in 0..columns {
                    let mean = (0..rows).map(|r| weights[start + r * step + c]).sum::<f64>() / rows as f64;
                    (0..rows).for_each(|r| weights[start + r * step + c] -= mean);
                }
            }
            if column_tokens {
                for r in 0..rows {
                    let row = &mut weights[start + r * step..start + r * step + columns];
                    let mean = row.iter().sum::<f64>() / columns as f64;
                    row.iter_mut().for_each(|w| *w -= mean);
                }
            }
        }
    }

    /// The part of centred weights that no relabelling of the tokens changes. Between tokens it
    /// is a multiple of the centred identity, between a token and a position it is zero, and
    /// between positions it is everything.
    pub(crate) fn symmetric(self, weights: &[f64]) -> Vec<f64> {
        let mut part = weights.to_vec();
        for (start, step, row_tokens, column_tokens) in self.blocks() {
            if !row_tokens && !column_tokens {
                continue;
            }
            let trace: f64 = (0..TOKENS).map(|r| weights[start + r * step + r]).sum();
            let scale = if row_tokens && column_tokens {
                trace / (TOKENS - 1) as f64
            } else {
                0.0
            };
            for r in 0..size(row_tokens) {
                for c in 0..size(column_tokens) {
                    let same = if r == c { 1.0 } else { 0.0 };
                    part[start + r * step + c] = scale * (same - 1.0 / TOKENS as f64);
                }
            }
        }
        part
    }

    pub(crate) fn outside(self, weights: &[f64]) -> Vec<f64> {
        let mut rest = weights.to_vec();
        add(&mut rest, -1.0, &self.symmetric(weights));
        rest
    }

    /// Independent normal weights, without the part that does nothing.
    pub(crate) fn gaussian(self, rng: &mut Rng, scale: f64) -> Vec<f64> {
        let mut weights: Vec<f64> = (0..self.places().2).map(|_| scale * rng.normal()).collect();
        self.centre(&mut weights);
        weights
    }

    /// Half the difference between the weights and those with the two heads of a layer exchanged.
    pub(crate) fn separation(self, weights: &[f64], layer: usize) -> Vec<f64> {
        let (wide, out) = (self.second(), self.out());
        let (second_at, output_at, _) = self.places();
        let other = |copy: usize| [0, 2, 1][copy];
        // The spaces that the heads of the first layer write are exchanged for all that read them.
        let swap = |a: usize| other(a / WIDTH) * WIDTH + a % WIDTH;
        // The place of the weight that takes the place `i` in the exchange.
        let partner = |i: usize| {
            if i < second_at {
                if layer == 1 { (i + WIDTH * WIDTH) % second_at } else { i }
            } else if i < output_at {
                let i = i - second_at;
                let (head, a, b) = (i / wide / wide, i / wide % wide, i % wide);
                second_at
                    + if layer == 1 {
                        (head * wide + swap(a)) * wide + swap(b)
                    } else {
                        (i + wide * wide) % (output_at - second_at)
                    }
            } else {
                let i = i - output_at;
                let (token, copy, a) = (i / out, i % out / wide, i % wide);
                output_at
                    + token * out
                    + if layer == 1 {
                        copy * wide + swap(a)
                    } else {
                        other(copy) * wide + a
                    }
            }
        };
        weights.iter().enumerate().map(|(i, w)| 0.5 * (w - weights[partner(i)])).collect()
    }
}

/// Training on all sequences or on some of them, with weight decay.
pub(crate) struct Training {
    pub(crate) model: Transformer,
    pub(crate) sequences: Vec<Sequence>,
    pub(crate) decay: f64,
}

impl Training {
    pub(crate) fn new(heads: usize, decay: f64) -> Self {
        Training {
            model: Transformer { heads },
            sequences: sequences(),
            decay,
        }
    }

    pub(crate) fn slope(&self, weights: &[f64]) -> (f64, Vec<f64>) {
        let mut slope = vec![0.0; weights.len()];
        let loss = self.model.loss(weights, &self.sequences.iter().collect::<Vec<_>>(), &mut slope);
        self.model.centre(&mut slope);
        add(&mut slope, self.decay, weights);
        (loss, slope)
    }

    /// The gradient flow up to a time, by the third-order method of Bogacki and Shampine with
    /// steps that keep its estimate of the error of every weight below `ERROR`.
    pub(crate) fn flow(&self, start: &[f64], until: f64) -> Vec<f64> {
        const ERROR: f64 = 1e-5;
        let mut weights = start.to_vec();
        let (mut time, mut step) = (0.0, 0.1f64);
        let mut slope = self.slope(&weights).1;
        while time < until {
            step = step.min(until - time);
            let at = |parts: &[(f64, &[f64])]| {
                let mut trial = weights.clone();
                parts.iter().for_each(|(part, slope)| add(&mut trial, -step * part, slope));
                trial
            };
            let second = self.slope(&at(&[(0.5, &slope)])).1;
            let third = self.slope(&at(&[(0.75, &second)])).1;
            let next = at(&[(2.0 / 9.0, &slope), (1.0 / 3.0, &second), (4.0 / 9.0, &third)]);
            let fourth = self.slope(&next).1;
            let mut error: f64 = 0.0;
            for i in 0..weights.len() {
                let gap = -5.0 / 72.0 * slope[i] + second[i] / 12.0 + third[i] / 9.0 - fourth[i] / 8.0;
                error = error.max((step * gap).abs());
            }
            if error < ERROR {
                time += step;
                weights = next;
                slope = fourth;
            }
            step *= (0.9 * (ERROR / (error + 1e-300)).cbrt()).clamp(0.2, 3.0);
        }
        weights
    }

    /// The least and the largest curvature of the loss at symmetric weights in the directions of
    /// `part`, by the method of Lanczos on differences of gradients.
    pub(crate) fn curvatures(&self, weights: &[f64], part: impl Fn(&[f64]) -> Vec<f64>) -> (f64, f64) {
        const STEPS: usize = 60;
        const REACH: f64 = 1e-4;
        let curve = |direction: &[f64]| {
            let moved = |sign: f64| {
                let mut at = weights.to_vec();
                add(&mut at, sign * REACH, direction);
                self.slope(&at).1
            };
            let mut change = moved(1.0);
            add(&mut change, -1.0, &moved(-1.0));
            change.iter_mut().for_each(|c| *c /= 2.0 * REACH);
            part(&change)
        };
        let mut rng = Rng::new(SEED);
        let mut directions: Vec<Vec<f64>> = Vec::new();
        let mut next = part(&self.model.gaussian(&mut rng, 1.0));
        let (mut diagonal, mut beside) = (Vec::new(), Vec::new());
        for _ in 0..STEPS {
            let length = norm(&next);
            next.iter_mut().for_each(|x| *x /= length);
            directions.push(next.clone());
            let mut image = curve(&next);
            diagonal.push(dot(&image, &next));
            for _ in 0..2 {
                for d in &directions {
                    let along = dot(&image, d);
                    add(&mut image, -along, d);
                }
            }
            // What rounding has put outside the directions of `part` would grow with every step.
            image = part(&image);
            if norm(&image) < 1e-7 {
                break;
            }
            beside.push(norm(&image));
            next = image;
        }
        // The outer eigenvalues of the tridiagonal matrix, by bisection on the number of
        // eigenvalues below a value.
        let below = |value: f64| {
            let (mut count, mut pivot) = (0, 1.0);
            for i in 0..diagonal.len() {
                let link = if i > 0 { beside[i - 1] * beside[i - 1] / pivot } else { 0.0 };
                pivot = diagonal[i] - value - link;
                if pivot == 0.0 {
                    pivot = 1e-300;
                }
                count += usize::from(pivot < 0.0);
            }
            count
        };
        // The smallest value with at least `rank` eigenvalues below it.
        let eigenvalue = |rank: usize| {
            let (mut low, mut high) = (-10.0, 10.0);
            while high - low > 1e-9 {
                let middle = 0.5 * (low + high);
                if below(middle) >= rank {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            high
        };
        (eigenvalue(1), eigenvalue(diagonal.len()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slope_is_that_of_the_loss() {
        let training = Training::new(2, 0.01);
        let mut rng = Rng::new(1);
        let weights = training.model.gaussian(&mut rng, 0.5);
        let direction = training.model.gaussian(&mut rng, 1.0);
        let total = |step: f64| {
            let mut at = weights.clone();
            add(&mut at, step, &direction);
            training.slope(&at).0 + 0.5 * training.decay * dot(&at, &at)
        };
        let expected = (total(1e-5) - total(-1e-5)) / 2e-5;
        let slope = training.slope(&weights).1;
        assert!((dot(&slope, &direction) - expected).abs() < 1e-7 * expected.abs().max(1.0));
    }

    /// The weights that read and write tokens under other names.
    fn relabelled(model: Transformer, weights: &[f64], names: &[usize]) -> Vec<f64> {
        let mut moved = weights.to_vec();
        for (start, step, row_tokens, column_tokens) in model.blocks() {
            for r in 0..size(row_tokens) {
                for c in 0..size(column_tokens) {
                    let to_row = if row_tokens { names[r] } else { r };
                    let to_column = if column_tokens { names[c] } else { c };
                    moved[start + to_row * step + to_column] = weights[start + r * step + c];
                }
            }
        }
        moved
    }

    #[test]
    fn the_symmetric_part_is_the_mean_over_all_relabellings() {
        let training = Training::new(2, 0.0);
        let model = training.model;
        let weights = model.gaussian(&mut Rng::new(2), 1.0);
        let mut mean = vec![0.0; weights.len()];
        for code in 0..TOKENS.pow(TOKENS as u32) {
            let names: Vec<usize> = (0..TOKENS).map(|place| code / TOKENS.pow(place as u32) % TOKENS).collect();
            if (0..TOKENS).all(|i| !names[..i].contains(&names[i])) {
                add(&mut mean, 1.0 / 120.0, &relabelled(model, &weights, &names));
            }
        }
        add(&mut mean, -1.0, &model.symmetric(&weights));
        assert!(norm(&mean) < 1e-10);
        let names = [2, 0, 1, 4, 3];
        let gap = training.slope(&weights).0 - training.slope(&relabelled(model, &weights, &names)).0;
        assert!(gap.abs() < 1e-12);
    }

    #[test]
    fn exchanging_two_heads_of_a_layer_keeps_the_loss() {
        let training = Training::new(2, 0.0);
        let weights = training.model.gaussian(&mut Rng::new(3), 1.0);
        for layer in [1, 2] {
            let mut exchanged = weights.clone();
            add(&mut exchanged, -2.0, &training.model.separation(&weights, layer));
            let gap = training.slope(&weights).0 - training.slope(&exchanged).0;
            assert!(gap.abs() < 1e-12);
            assert!(norm(&training.model.separation(&weights, layer)) > 1.0);
        }
    }

    #[test]
    fn the_curvatures_bound_those_of_single_directions() {
        // At zero weights the curvature is computed below from single directions: the least
        // curvature is at most that of any of them, and the direction with a shift of the decay
        // changes it by the shift.
        let free = Training::new(1, 0.0);
        let zero = vec![0.0; free.model.places().2];
        let least = |training: &Training| training.curvatures(&zero, |w| training.model.outside(w)).0;
        let value = least(&free);
        let held = Training::new(1, 0.02);
        assert!((least(&held) - value - 0.02).abs() < 1e-6);
        let end = held.flow(&zero, 2_000.0);
        let (across, largest) = held.curvatures(&end, |w| held.model.outside(w));
        let mut rng = Rng::new(5);
        for _ in 0..20 {
            let direction = held.model.outside(&held.model.gaussian(&mut rng, 1.0));
            let mut moved = end.clone();
            add(&mut moved, 1e-4, &direction);
            let quotient = dot(&held.slope(&moved).1, &direction) / 1e-4 / dot(&direction, &direction);
            assert!(
                quotient > across && quotient < largest && across > 1e-3,
                "{quotient} {across} {largest}"
            );
        }
    }
}
