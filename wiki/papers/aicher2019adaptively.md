---
type: paper
title: "Adaptively Truncating Backpropagation Through Time to Control Gradient Bias"
authors: ["Christopher Aicher", "Nicholas J. Foti", "Emily B. Fox"]
year: 2020
venue: "Proceedings of The 35th Uncertainty in Artificial Intelligence Conference, PMLR 115:799-808"
arxiv: "1905.07473"
summary: Bounds the bias of truncated backpropagation through time under a geometric decay of the backpropagated gradient in expectation, and adapts the truncation length to keep the bias below a tolerance.
review: draft
---

## What it shows

- **A geometric bias bound** (Theorem 1): under assumption (A-1), that the expected norm of the backpropagated gradient decays geometrically for large lags, and (A-2), a bound on the derivative of the state with respect to the parameters, the absolute bias of the truncated estimator is bounded by a term that decays geometrically once the truncation length is past the lag at which (A-1) starts, and the relative bias by a bound that decays geometrically for large truncation lengths. The smallest truncation length with relative bias below a given tolerance is therefore small.
- **A convergence rate for biased gradients** (Theorem 2): with the relative bias bounded below one and the usual assumptions of a Lipschitz gradient and a bounded variance, stochastic gradient descent converges at the rate of the unbiased case times the factor of one over one minus the bias.
- **An adaptive scheme** (Section 4, Algorithm 1): the paper estimates the decay rate and the relative bias from a minibatch of backpropagated gradient norms and varies the truncation length to keep the estimated relative bias below a tolerance; the update step is scaled by the square root of the truncation length to account for the decreasing variance of the estimator as the truncation length grows, and without that scaling the increase in the computational cost per step is not offset.
- **Experiments** (Sections 5.1 and 5.2): on a synthetic copy task with a memory of a fixed number of steps, truncation lengths below the memory do not learn and lengths above it converge more slowly; the adaptive scheme matches or beats the best fixed length while controlling the relative bias, on the copy task and on word-level language modeling on PTB and WikiText-2.
- **The decay assumption holds empirically** (Section 5.3): at the best parameters the expected gradient norms decay geometrically for large lags on the copy tasks and on both language corpora, while individual gradient norms are noisy; the authors note that in high-dimensional hidden states a few non-decaying dimensions make the Euclidean-norm estimate of the decay factor close to one (Section 5.4).

## Limits

- The bias bound needs (A-1), which the paper formalizes the heuristic "memory" assumption into; a uniformly contracting recurrence satisfies it, but the theorem is about a condition that restricts the parameters, and the authors note that restricting the parameters to a contraction, as earlier stable-training work did, prevents the recurrence from learning long-term dependencies (Section 2.2).
- When (A-1) is violated during training, the adaptive scheme falls back to a fixed large truncation and no bias control holds; the theory assumes the stationary points of interest satisfy (A-1) and that the iterate eventually stays in a neighborhood where it holds (Section 3.3).
- The estimator of the decay factor is heuristic: the regression estimate is not guaranteed to be an upper bound, and the Euclidean norm over dimensions that matter little for the parameter gradient can make it close to one in high dimension (Sections 4.2 and 5.4).
- The experiments are on two-layer and one-layer LSTMs with SGD, a synthetic copy task and word-level language modeling; the truncation lengths studied are up to 300 (Sections 5.1 and 5.2).