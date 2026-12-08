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

- States the classical bias-variance decomposition of the squared test error, in the form that averages over the training sample and in the form that conditions on it and averages only over the label noise (Section 2.1, Eqs. (1) and (2)).
- Argues that modern learning algorithms have several sources of randomness, so the classical decomposition attributes too much to a single variance term, and proposes a symmetric decomposition of the variance into terms for the training data, the initialization and the labels (Section 2.2, Proposition 1).
- Computes the terms of that decomposition exactly for random feature kernel regression in a proportional high-dimensional limit, with Gaussian inputs, a linear teacher and Gaussian label noise (Section 3, Theorem 1).
- Shows that in that model the bias of the symmetric decomposition is non-increasing in the number of features per sample, while the interaction terms between sampling and initialization diverge at the interpolation threshold (Corollary 1); the bias of the semi-classical decomposition, which conditions on the random features, diverges there too (Section 4.1).

## Limits

- The exact results concern random feature kernel regression in an asymptotic limit, not networks that learn their features.
- The symmetric decomposition prescribes how to attribute variance to sources; it does not by itself say which source dominates in a given model.
