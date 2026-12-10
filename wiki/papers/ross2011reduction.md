---
type: paper
title: "A Reduction of Imitation Learning and Structured Prediction to No-Regret Online Learning"
authors: ["Stephane Ross", "Geoffrey J. Gordon", "J. Andrew Bagnell"]
year: 2011
venue: "Proceedings of the 14th International Conference on Artificial Intelligence and Statistics (AISTATS 2011), PMLR 15:627-635"
arxiv: "1011.0686"
summary: Shows that a policy trained by supervised learning on an expert's states can cost quadratically in the horizon, that this bound is tight, and that DAgger reduces the cost to a term linear in the horizon.
review: draft
---

## What it shows

- **The supervised approach costs at most quadratically in the horizon** (Theorem 2.1, Section 2.1, from Ross and Bagnell 2010): a policy whose 0-1 loss with respect to the expert is the error rate under the expert's distribution of states has a cost of at most the expert's cost plus the square of the horizon times that rate, for any task cost bounded in the unit interval.
- **The bound is tight** (Section 2.1): the paper says there are problems on which the extra cost grows quadratically in the horizon, and quotes Kääriäinen's sequence-prediction example, in which an error rate on the next output with the previous correct output as input leads to an expected number of mistakes of the order of the squared horizon times the rate.
- **DAgger reduces the cost to linear in the horizon** (Theorems 3.1 and 3.2, Section 3): an iterative algorithm that aggregates the states visited by the policies it trains, with a number of iterations of order the horizon up to logarithmic factors, reaches a cost of at most the expert's plus a constant times the horizon times the per-step loss.
- **A mistake moves the learner off the expert's distribution** (Section 1): the paper's explanation is that as soon as the learner makes a mistake it encounters observations unlike those of the expert, so that the errors compound.
- **Structured prediction is the degenerate case** (Section 5.3): the paper treats structured prediction as imitation learning with deterministic dynamics that simply pass earlier predictions on as inputs for later ones.

## Limits

- The guarantee is about the expected cost under the distribution of states the learned policy itself induces; it is not a guarantee for every trajectory, and the bound is vacuous when the squared horizon times the rate exceeds the range of the cost.
- The theorem's proof is in Ross and Bagnell 2010, which this note does not cite; the paper states the result with a one-line proof and refers to the earlier work.
- The experiments are on a racing game, a platform game and a handwriting benchmark with linear controllers and linear SVMs (Section 5), not on neural sequence models.
