---
type: paper
title: "Stochastic Sign Descent Methods: New Algorithms and Better Theory"
authors: [Mher Safaryan, Peter Richtárik]
year: 2021
venue: International Conference on Machine Learning (ICML)
arxiv: "1905.12938"
summary: Proves that sign descent converges for smooth non-convex objectives under a bound on the probability that each sign of the stochastic gradient is correct, and gives a counterexample when that bound fails.
review: draft
---

## What it shows

- States the success-probability bound (SPB): the sign of each coordinate of the stochastic gradient equals the sign of the true gradient with probability strictly above one half (Assumption 1).
- Proves that single-node signSGD with step sizes that decrease as the inverse square root of the step reaches a stationary point at the rate of SGD, in a norm induced by the success probabilities (Theorem 5), and that a constant step size converges to a neighbourhood whose size is proportional to it (Eq. (8)).
- Gives a two-dimensional least-squares problem and a stochastic gradient oracle on which signSGD stays on a line for every step size, because the sign of the stochastic gradient is uninformative there (Section 3.2).
- Extends the convergence result to parallel signSGD with majority vote (Theorem 7) and analyses a momentum method with a stochastic sign operator in the shared-data, homogeneous setting (Theorem 8).

## Limits

The convergence rate is stated in a norm induced by the success probabilities, so it can be arbitrarily slow when those probabilities are close to one half (Section 5.1). The counterexample and the single-node theorem are about a differentiable objective with coordinate-wise smoothness; neither is a statement about a network's objective.
