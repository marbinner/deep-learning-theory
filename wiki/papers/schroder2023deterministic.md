---
type: paper
title: "Deterministic equivalent and error universality of deep random features learning"
authors: [Dominik Schröder, Hugo Cui, Daniil Dmitriev, Bruno Loureiro]
year: 2024
venue: "Journal of Statistical Mechanics: Theory and Experiment 2024(10), 104017"
doi: 10.1088/1742-5468/ad65e2
arxiv: "2302.00401"
summary: Proves deterministic equivalents for the sample covariance and Gram matrices of deep random features, with explicit error bounds, and uses them to prove universality of the ridge test error.
review: draft
---

## What it shows

- Proves a functional anisotropic deterministic equivalent for the sample covariance and Gram matrices of one random features layer, against arbitrary deterministic test matrices, with an explicit stochastic-domination error bound whose dependence on the distance of the spectral parameter from the positive real axis is a negative ninth power.
- Iterates the one-layer equivalence through the depth of a deep random features network, obtaining deterministic equivalents for the traces of the layer-wise sample covariance and Gram matrices.
- Uses the equivalences to prove Gaussian universality and a sharp asymptotic formula for the test error of ridge regression in the well-specified deep random features model, and characterizes a depth-induced implicit regularization.

## Limits

The deterministic equivalent requires Lipschitz activation functions with zero Gaussian mean, Gaussian hidden weights, a concentrated input Gram matrix, and a spectral parameter bounded away from the positive real axis; the error bound degrades as a high power of the inverse distance to the spectrum. The universality theorem is stated for ridge regression with matched target and learner layers, while the general convex-loss case is a conjecture supported by numerical evidence.
