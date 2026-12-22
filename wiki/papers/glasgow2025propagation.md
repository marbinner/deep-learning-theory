---
type: paper
title: "Propagation of Chaos in One-hidden-layer Neural Networks beyond Logarithmic Time"
authors: [Margalit Glasgow, Denny Wu, Joan Bruna]
year: 2025
venue: "arXiv preprint"
arxiv: "2504.13110"
summary: "Bounds the distance between a two-layer network of polynomial width and its mean-field limit over training times that grow as a power of the input dimension, and applies the bound to a target of one input direction."
review: draft
---

## What it shows

The network is an average of $m$ units without output weights, with input weights on the unit sphere, trained by projected gradient descent in the mean-field scaling.

> [!notation]
> - $\kappa$ — the information exponent of the target: the lowest degree in its Hermite expansion above zero.
> - $\delta$ — the error that the mean-field limit has to reach.

- **Theorem 1.** If the problem is regular and symmetric, the mean-field limit is stable along its path and the loss is strongly convex near the units it converges to, the distance between the network and the limit is bounded by a quantity that a differential equation along the path of the limit gives. The bound need not grow exponentially with time.
- **Theorem 2.** The inputs are standard Gaussian, and the target is the activation, an even polynomial with $\kappa\ge4$, applied to one direction. The mean-field limit then reaches the error $\delta$ within a time of the order of at most $d^{(\kappa-2)/2}\delta^{-(\kappa-1)}$. A number of examples and of units that is a fixed power of $d$ is enough for the network to follow it up to this time.

## Limits

- The time in Theorem 2 is an upper bound, in order. The inputs are isotropic, and the activation is the one of the target.
- The information exponent has to be above two. For two the time is logarithmic in $d$ (Section 3.3).
