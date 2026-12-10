---
type: paper
title: "Multiplicative noise and heavy tails in stochastic optimization"
authors: [Liam Hodgkinson, Michael W. Mahoney]
year: 2021
venue: "Proceedings of the 38th International Conference on Machine Learning (ICML 2021), PMLR 139:4262-4274"
arxiv: "2006.06293"
summary: Shows that multiplicative noise in a random recurrence, as SGD has through its data-dependent contraction factor, makes the stationary distribution of the parameters heavy-tailed.
review: draft
---

## What it shows

- Writes minibatch SGD on ridge regression as a random linear recurrence whose multiplicative factor is built from the sample covariance of the batch, so that the update has a multiplicative term as well as an additive one.
- Proves that if the input distribution has full support on the input space, every stationary distribution of that recursion is heavy-tailed, even when the inputs and the labels have finite moments of every order.
- Proves for a general Lipschitz stochastic optimizer that if the map contracts on average but expands with positive probability, the stationary distribution is bounded between two power laws, and the exponent of the lower bound is set by the expansion (Theorem 1).
- Identifies the factors that decrease the tail exponent: a smaller batch, a larger step size, more dispersed data and more regularization.
- Shows in experiments on a one-dimensional non-convex objective that both heavy-tailed additive noise and multiplicative noise readily enable jumps between basins, and on a two-layer network with 16 hidden units fitted to the Musk dataset that SGD hops between basins, a feature not shared by perturbed GD with only additive noise.

## Limits

- The sharpest results are for linear regression; the general theorem gives bounds between two power laws and not the exact exponent.
- The paper argues that adaptive optimizers such as momentum and Adam can suppress heavy tails, and cites the observation that the noise is typically Gaussian for large batches, which it says is incompatible with a generalized central limit theorem account.
- The stationary distribution is the limit of infinitely many iterates at a fixed step size; the paper does not relate it to the parameters of a finite training run.
