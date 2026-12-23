//! How many numbers the rest of the loss curve of a linear network with three or more layers depends
//! on: the rank of the derivatives of the loss in the weights, in exact arithmetic.

use crate::loss_curve_data_rank::{Problem, Shape};
use crate::nonlinear_state_rank::Activation::Linear;
use crate::search_by_width::each;
use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "numbers-that-a-deep-linear-network-needs",
    title: "The numbers that the loss curve of a linear network with three or more layers depends on",
    method: "A linear network with *L* layers, *d* inputs and *c* outputs is trained by gradient flow on the squared loss of \
             *n* examples. Inputs, labels and starting weights are drawn at random from the integers modulo the prime \
             2⁶¹ − 1, and all sums and products are exact in this field. The time derivatives of the loss at the start \
             are computed from the power series of the weights, together with their derivatives in every weight. The \
             rank of the matrix of these derivatives is the number of independent numbers of the start that the loss \
             curve depends on near this start. A rank modulo a prime can only be too small. It is compared with the \
             number of weights that the data see, less the dimension of a typical orbit of the rotations of the hidden \
             layers, less that of the rotations of the outputs that the loss does not see, less one for each hidden layer \
             that is at least as wide as its two neighbours together. The width of the input counts as the smaller of *n* \
             and *d*. The shapes are all those with *d* up to 2, *c* up to 4, *n* up to 3, and two hidden layers with up to \
             5 units or three with up to 3 units, that have at most 42 weights.",
    file: file!(),
    run,
};

/// The dimension of a typical orbit of the rotations of `m` coordinates on matrices with `m` rows and
/// `s` columns.
fn orbit(m: usize, s: usize) -> usize {
    let kept = m.saturating_sub(s);
    (m * m - m) / 2 - (kept * kept - kept) / 2
}

impl Shape {
    /// The number of the upper bound.
    fn quotient(&self) -> usize {
        let mut widths = self.widths.clone();
        widths[0] = widths[0].min(self.examples);
        let (inputs, last) = (widths[0], widths.len() - 1);
        let unseen = orbit(widths[last].saturating_sub(inputs), widths[last - 1]);
        let layers = widths
            .windows(3)
            .map(|w| orbit(w[1], w[0] + w[2]) + usize::from(w[1] >= w[0] + w[2]));
        self.seen() - layers.sum::<usize>() - unseen
    }

    /// The number of the lower bound for three or more layers.
    fn spectral(&self) -> usize {
        let last = self.widths.len() - 1;
        let rank = self.widths[0].min(self.examples).min(self.widths[last]);
        (2 * rank + 1) * self.widths[1..last].iter().min().expect("a hidden layer")
    }

    fn count(&self) -> usize {
        let weights = self.weights();
        Problem::random(self.clone(), Linear).rank(weights)
    }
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
    let shown: Vec<(usize, usize, usize)> = [(2, 1, 9), (3, 1, 9), (3, 2, 6), (4, 1, 4)]
        .into_iter()
        .flat_map(|(layers, outer, most)| {
            [1, 2, 3, 4, 6, 9]
                .map(|m| (layers, outer, m))
                .into_iter()
                .filter(move |x| x.2 <= most)
        })
        .collect();
    let counts = each(shown.len() as u64, |at| {
        let (layers, outer, m) = shown[at as usize];
        Shape::new(outer, &vec![m; layers - 1], outer, outer).count()
    });
    for ((layers, outer, m), count) in shown.into_iter().zip(counts) {
        let expected = match layers {
            2 => 2,
            3 => (2 * outer + 1) * m,
            _ => m * (m + 7) / 2,
        };
        exactly(
            format!("*L* = {layers}, *d* = *c* = *n* = {outer}, all hidden widths {m}: independent numbers in the loss curve"),
            count,
            expected,
        );
    }
    let two = (1..=5).flat_map(|a| (1..=5).map(move |b| vec![a, b]));
    let three = (1..=3).flat_map(|a| (1..=3).flat_map(move |b| (1..=3).map(move |c| vec![a, b, c])));
    let hidden: Vec<Vec<usize>> = two.chain(three).collect();
    let mut shapes = Vec::new();
    for inputs in 1..=2 {
        for outputs in 1..=4 {
            for n in 1..=3 {
                shapes.extend(hidden.iter().map(|hidden| Shape::new(inputs, hidden, outputs, n)));
            }
        }
    }
    shapes.retain(|shape| shape.weights() <= 42);
    let compared = each(shapes.len() as u64, |at| {
        let shape = &shapes[at as usize];
        let count = shape.count();
        (count == shape.quotient(), count >= shape.spectral())
    });
    let all = compared.len();
    exactly(
        format!("shapes for which the count is that of the upper bound, of {all}"),
        compared.iter().filter(|x| x.0).count(),
        all,
    );
    exactly(
        format!("shapes for which the count is at least the lower bound, of {all}"),
        compared.iter().filter(|x| x.1).count(),
        all,
    );
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_layer_costs_one_number_more() {
        // The rotations of three coordinates move a vector and a covector on a manifold of dimension 3.
        assert_eq!(orbit(3, 2), 3);
        // One hidden layer of width 3 between one input and one output: the function and the kernel.
        assert_eq!(Shape::new(1, &[3], 1, 1).quotient(), 2);
        assert_eq!(Shape::new(1, &[3, 3], 1, 1).quotient(), 9);
    }
}
