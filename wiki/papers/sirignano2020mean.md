---
type: paper
title: "Mean Field Analysis of Neural Networks: A Law of Large Numbers"
authors: [Justin Sirignano, Konstantinos Spiliopoulos]
year: 2020
venue: SIAM Journal on Applied Mathematics 80(2), 725–752
arxiv: "1805.01053"
doi: 10.1137/18M1192184
summary: Proves rigorously that the empirical distribution of the parameters of a one-hidden-layer network trained by SGD converges to the solution of a nonlinear PDE.
review: draft
---

## What it shows

- Studies a one-hidden-layer network trained by SGD on the square loss, with a constant learning rate and a normalization of the output by the width.
- Under Assumption 1.1 (a bounded activation with bounded first two derivatives, i.i.d. data with fourth moments, and an initialization with exponential moments), proves that the scaled empirical measure converges in distribution to the unique solution of a measure evolution equation (Theorem 1.2).
- Proves convergence in probability and identifies the limit as the solution of a nonlinear PDE when the initial distribution has a density (Corollary 1.4).
- Proves propagation of chaos: the parameters of different units become independent in the limit (Theorem 1.6).
- Reports numerical experiments on MNIST in which the parameter distribution stabilizes as the width grows.

## Limits

The result is for one-hidden-layer networks. It assumes a bounded activation with bounded first two derivatives; it does not cover unbounded activations such as ReLU.