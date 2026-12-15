---
type: paper
title: "Understanding Double Descent Requires a Fine-Grained Bias-Variance Decomposition"
authors: [Ben Adlam, Jeffrey Pennington]
year: 2020
venue: Proceedings of the Thirty-fourth Conference on Neural Information Processing Systems (NeurIPS 2020)
arxiv: "2011.03321"
summary: Shows that the classical bias-variance decomposition is too coarse to explain double descent, and computes a symmetric decomposition of the variance for random feature regression.
review: draft
---

## What it shows

- States the classical bias-variance decomposition of the squared test error at a test point (Eq. 1), and, under the convention that conditions on the training inputs and averages only over the label noise, the form that gives the test error as bias plus variance (Eq. 2) (Section 2.1).
- Argues that modern learning algorithms have several sources of randomness whose individual contributions are not visible in the total variance, that decomposing the variance with the law of total variance then leads to ambiguous attributions, and proposes a symmetric decomposition of the variance into terms for the sampling, the initialization and the labels (Section 2.2, Proposition 1).
- Computes the terms of that decomposition exactly for random feature kernel regression in a proportional high-dimensional limit, with Gaussian inputs, a linear teacher and Gaussian label noise (Section 3, Theorem 1).
- Shows that in that model, in the ridgeless setting, the bias of the symmetric decomposition is non-increasing in the number of features per sample, while the interaction terms between sampling and initialization, `V_{PX}` and `V_{PX\boldsymbol{\varepsilon}}`, diverge at the interpolation threshold (Corollary 1); the bias of the semi-classical decomposition, which conditions on the random features, diverges there too (Section 4.1).

## Limits

- The exact results concern random feature kernel regression in an asymptotic limit, not networks that learn their features.
- The symmetric decomposition prescribes how to attribute variance to sources; it does not by itself say which source dominates in a given model.
