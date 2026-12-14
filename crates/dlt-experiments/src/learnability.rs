//! Signed singletons and triple products on a uniform Boolean cube. The raw
//! data, feature selection and evaluation against the hidden truth are separate.
use dlt_figures::rng::Rng;

pub mod rotated;

pub type Product = [u32; 3];

pub fn products(d: usize) -> Vec<Product> {
    assert!((3..=256).contains(&d));
    let mut out = Vec::new();
    for a in 0..d as u32 {
        out.push([a, a, a]);
    }
    for a in 0..d as u32 {
        for b in a + 1..d as u32 {
            for c in b + 1..d as u32 {
                out.push([a, b, c]);
            }
        }
    }
    out
}

pub fn information(beta: f64) -> f64 {
    assert!(beta > 0. && beta < 1.);
    ((1. + beta) * beta.ln_1p() + (1. - beta) * (-beta).ln_1p()) / 2.
}

pub fn threshold(modes: usize, beta: f64) -> f64 {
    (2. * modes as f64).ln() / information(beta)
}

pub fn sample_count(modes: usize, beta: f64, multiple: f64) -> usize {
    assert!(multiple > 0.);
    (multiple * threshold(modes, beta)).round().max(1.) as usize
}

// Adjacent probability ratios starting at a mode avoid large binomial coefficients.
fn binomial(n: usize, p: f64) -> Vec<f64> {
    let mode = (((n + 1) as f64 * p) as usize).min(n);
    let mut pmf = vec![0.; n + 1];
    pmf[mode] = 1.;
    for i in (1..=mode).rev() {
        pmf[i - 1] = pmf[i] * i as f64 / (n + 1 - i) as f64 * (1. - p) / p;
    }
    for i in mode..n {
        pmf[i + 1] = pmf[i] * (n - i) as f64 / (i + 1) as f64 * p / (1. - p);
    }
    let total = pmf.iter().sum::<f64>();
    for v in &mut pmf {
        *v /= total;
    }
    pmf
}

/// Lower bound on the empirical scan's success probability and upper bound
/// for any learner. Success is strictly more than half the available gain.
pub fn bounds(modes: usize, n: usize, beta: f64) -> (f64, f64) {
    assert!(modes > 0 && n > 0 && beta > 0. && beta < 1.);
    let null = binomial(n, 0.5);
    let planted = binomial(n, (1. + beta) / 2.);
    let (mut tail, mut budget) = (0., 0.5 / modes as f64);
    let (mut lower, mut upper) = (0., 0.);
    for k in (0..=n).rev() {
        tail += null[k];
        let coefficient = 2. * k as f64 / n as f64 - 1.;
        if (coefficient - beta).powi(2) < 0.5 * beta * beta {
            lower += planted[k] * (1. - 2. * (modes - 1) as f64 * tail).max(0.);
        }
        if budget > 0. {
            if budget >= null[k] {
                upper += planted[k];
                budget -= null[k];
            } else {
                upper += planted[k] * (budget / null[k]);
                budget = 0.;
            }
        }
    }
    (lower.min(1.), upper.min(1.))
}

#[derive(Clone, Copy, Debug)]
pub struct Truth {
    pub index: usize,
    pub sign: f64,
    pub beta: f64,
}

/// The last column of each group of d+1 words is the label. Low bits come
/// first, one represents -1, and unused high bits are zero in every column.
pub fn draw(d: usize, features: &[Product], n: usize, beta: f64, seed: u64) -> (Vec<u32>, Truth) {
    assert!(n > 0 && n <= u32::MAX as usize && beta > 0. && beta <= 1.);
    let mut choice = Rng::new(10_000 + seed);
    let mut inputs = Rng::new(20_000 + seed);
    let mut flips = Rng::new(30_000 + seed);
    let index = (choice.uniform() * features.len() as f64) as usize;
    let sign = if choice.uniform() < 0.5 { 1. } else { -1. };
    let mut words = Vec::with_capacity(n.div_ceil(32) * (d + 1));
    let [a, b, c] = features[index].map(|i| i as usize);
    for offset in (0..n).step_by(32) {
        let active = (n - offset).min(32);
        let mask = u32::MAX >> (32 - active);
        let base = words.len();
        for _ in 0..d {
            words.push(((inputs.uniform() * 4294967296.) as u32) & mask);
        }
        let mut labels = words[base + a] ^ words[base + b] ^ words[base + c];
        if sign < 0. {
            labels ^= mask;
        }
        for bit in 0..active {
            if flips.uniform() >= (1. + beta) / 2. {
                labels ^= 1 << bit;
            }
        }
        words.push(labels);
    }
    (words, Truth { index, sign, beta })
}

pub fn errors(words: &[u32], d: usize, product: Product) -> u32 {
    let [a, b, c] = product.map(|v| v as usize);
    words.chunks_exact(d + 1).map(|x| (x[a] ^ x[b] ^ x[c] ^ x[d]).count_ones()).sum()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Peak {
    pub matches: u32,
    pub index: usize,
    pub ties: u32,
}

impl Peak {
    pub fn merge(&mut self, other: Self) {
        if self.matches < other.matches {
            *self = other;
        } else if self.matches == other.matches {
            self.index = self.index.min(other.index);
            self.ties += other.ties;
        }
    }
}

pub fn scan(words: &[u32], d: usize, n: usize, features: &[Product]) -> Peak {
    let mut best = Peak::default();
    for (index, &h) in features.iter().enumerate() {
        let e = errors(words, d, h);
        best.merge(Peak {
            matches: e.max(n as u32 - e),
            index,
            ties: 1,
        });
    }
    best
}

#[derive(Clone, Copy, Debug)]
pub struct Outcome {
    pub identified: bool,
    pub strict: bool,
    pub gain: f64,
    pub coefficient: f64,
}

pub fn score(peak: Peak, words: &[u32], d: usize, n: usize, features: &[Product], truth: Truth) -> Outcome {
    let e = errors(words, d, features[peak.index]);
    assert_eq!(e.max(n as u32 - e), peak.matches);
    let coefficient = 1. - 2. * e as f64 / n as f64;
    let target = if peak.index == truth.index { truth.sign * truth.beta } else { 0. };
    let identified = target * coefficient > 0.;
    let gain = (2. * target * coefficient - coefficient * coefficient) / truth.beta.powi(2);
    Outcome {
        identified,
        strict: identified && peak.ties == 1,
        gain,
        coefficient,
    }
}

use crate::{Expected, Experiment, Finding};

pub static EXPERIMENT: Experiment = Experiment {
    id: "hidden-feature-threshold",
    title: "When does the empirical third moment recover more than half the predictable loss?",
    file: file!(),
    method: "In d = 16 choose the hidden support uniformly among the singletons and triples, then its sign fairly. Flip each label independently with probability 0.25 on uniform sign inputs. Use seeds 9001–9256 at n = 27, 54, 108. Score the largest absolute empirical label correlation using its signed coefficient. Count runs recovering strictly more than half the available population loss reduction. Separately use d = 8 and seeds 9001–9064 at n = 19, 37, 74, 148. Rotate by orthogonalized Gaussian columns. Recover coordinate lines from observed edges, complete seven lines to a basis and predict zero on failure. Scan the same degrees in the recovered coordinates. Evaluate over all 256 vertices. Check the cubic and biased ReLU implementations against the chosen product on each vertex. Use the repository generator at seed plus 10000, 20000, 30000 and 40000 for support and sign, inputs, flips and rotation respectively. Full sampling and tie conventions are in the method.",
    run: experiment,
};

fn experiment() -> Vec<Finding> {
    let exact = |name: String, actual: usize, want: usize| Finding {
        name,
        value: actual as f64,
        expected: Expected::Near {
            value: want as f64,
            within: 0.,
        },
    };
    let mut findings = Vec::new();
    let features = products(16);
    for (n, want) in [(27, 68), (54, 174), (108, 253)] {
        let mut total = 0;
        for seed in 9001..=9256 {
            let (words, key) = draw(16, &features, n, 0.5, seed);
            let peak = scan(&words, 16, n, &features);
            total += usize::from(score(peak, &words, 16, n, &features, key).gain > 0.5);
        }
        findings.push(exact(format!("Known axes, {n} examples, successes out of 256"), total, want));
    }
    let mut error = 0f64;
    for (n, axes, success) in [(19, 3, 0), (37, 57, 37), (74, 64, 61), (148, 64, 64)] {
        let mut found = 0;
        let mut hits = 0;
        for seed in 9001..=9064 {
            let run = rotated::trial(seed, n);
            found += usize::from(run.basis_found);
            hits += usize::from(run.third_gain > 0.5);
            error = error.max(run.construction_error);
        }
        findings.push(exact(format!("Rotated, {n} examples, bases found out of 64"), found, axes));
        findings.push(exact(format!("Rotated, {n} examples, successes out of 64"), hits, success));
    }
    findings.push(Finding {
        name: "Maximum absolute error of the two network constructions".into(),
        value: error,
        expected: Expected::AtMost(1e-10),
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_scores_equal_scalar_products_with_padding() {
        let features = products(9);
        for n in [1, 31, 32, 33, 108] {
            let (data, truth) = draw(9, &features, n, 1., 8944);
            for (i, h) in features.iter().enumerate() {
                let mut sum = 0;
                for t in 0..n {
                    let val = |j: usize| {
                        if data[(t / 32) * 10 + j] & (1 << (t % 32)) == 0 {
                            1_i32
                        } else {
                            -1
                        }
                    };
                    sum += h.iter().fold(val(9), |u, &j| u * val(j as usize));
                }
                assert_eq!(n as i32 - 2 * errors(&data, 9, *h) as i32, sum);
                if i == truth.index {
                    assert_eq!(sum as f64, n as f64 * truth.sign);
                }
            }
        }
    }

    #[test]
    fn all_ties_keep_the_first_support() {
        let h = products(5);
        let v = scan(&[0; 6], 5, 1, &h);
        assert_eq!(
            v,
            Peak {
                index: 0,
                matches: 1,
                ties: h.len() as u32
            }
        );
        assert_eq!(sample_count(576, 0.5, 1.), 54);
    }

    #[test]
    fn bounds_bracket_exact_probability_on_a_small_cube() {
        // Average over every ordered training sample, support, sign and
        // sequence of flips. No simulation enters this check.
        let h = products(3);
        let beta = 0.75;
        let n = 3;
        let mut success = 0.;
        for input in 0..512 {
            let mut data = [input & 7, (input >> 3) & 7, (input >> 6) & 7, 0];
            for (index, &[a, b, c]) in h.iter().enumerate() {
                let clean = data[a as usize] ^ data[b as usize] ^ data[c as usize];
                for sign in [1., -1.] {
                    for noise in 0u32..8 {
                        data[3] = clean ^ noise ^ if sign > 0. { 0 } else { 7 };
                        let key = Truth { index, sign, beta };
                        let outcome = score(scan(&data, 3, n, &h), &data, 3, n, &h, key);
                        if outcome.gain > 0.5 {
                            let k = noise.count_ones() as i32;
                            success += 0.125f64.powi(k) * 0.875f64.powi(3 - k) / 4096.;
                        }
                    }
                }
            }
        }
        let (lower, upper) = bounds(h.len(), n, beta);
        assert!(lower > 0. && lower <= success && success <= upper && upper < 1.);
    }

    #[test]
    fn probability_budget_survives_long_binomial_tails() {
        for beta in [0.25, 0.5, 0.75] {
            let m = 2_763_776;
            for multiple in [0.25, 1., 3.] {
                let n = sample_count(m, beta, multiple);
                let (lo, hi) = bounds(m, n, beta);
                assert!(0. <= lo && lo <= hi + 1e-13 && hi <= 1.);
                if multiple == 3. {
                    assert!(lo > 0.95);
                }
            }
        }
    }
}
