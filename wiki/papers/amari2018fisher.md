---
type: paper
title: "Fisher Information and Natural Gradient Learning in Random Deep Networks"
authors: [Shun-ichi Amari, Ryo Karakida, Masafumi Oizumi]
year: 2019
venue: "Proceedings of the 22nd International Conference on Artificial Intelligence and Statistics (AISTATS 2019), PMLR 89:694-702"
arxiv: "1808.07172"
summary: Proves that the Fisher information matrix of a wide random fully connected network is block diagonal by unit up to terms that vanish with the width, and gives an explicit inverse of the unit-wise Fisher.
review: draft
---

## What it shows

- States that the parameter space of a network is a Riemannian manifold whose metric is the Fisher information matrix, and that the natural gradient is its steepest descent direction (Section 1 and Section 3).
- Proves that, in a random fully connected network with widths growing without bound, the Fisher information matrix is unit-wise block diagonal except for terms of stochastic order one over the square root of the width (Theorem 1, Section 4).
- Shows that the unit-wise Fisher of one neuron, when its input is a standard Gaussian vector, is a sum of a diagonal matrix and a rank-two matrix of weight-bias correlations, and gives the inverse explicitly, so that the natural gradient of a unit needs no numerical matrix inversion (Section 5).
- Extends the block-diagonal result to a residual network with a decay factor (Theorem 2, Section 6), and suggests a unit-wise algorithm for the ReLU case.
- Argues that the result justifies the quasi-diagonal natural gradient method of Ollivier, and proposes a unit-wise natural gradient algorithm built on the explicit inverse (Section 5 and Section 7).

## Limits

- The network has random weights and biases, and the analysis is a mean-field limit in the width; the paper says the result is expected to be useful for trained networks but does not test it on one.
- The unit-wise form assumes that the input to each unit is a centred Gaussian vector, which the paper says does not hold in general and is only approximately true for a randomly connected residual network (Section 5 and Section 6).
- The paper remarks that the approximate block-diagonal structure is not closed under matrix multiplication or inversion, so the inverse of the approximation is not an approximation of the inverse (Section 4, Remark).
