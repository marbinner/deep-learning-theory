---
type: paper
title: "Implicit Regularization of Random Feature Models"
authors: [Arthur Jacot, Berfin Şimşek, Francesco Spadaro, Clément Hongler, Franck Gabriel]
year: 2020
venue: Proceedings of the 37th International Conference on Machine Learning, PMLR 119:4631-4640
arxiv: "2002.08404"
summary: The average random-features predictor equals a kernel ridge predictor with an effective ridge larger than the nominal one, and equals the ridgeless kernel predictor exactly in the ridgeless overparameterized regime.
review: draft
---

## What it shows

- Shows by random matrix theory that the average of the random-features predictor over the random features is close to the kernel ridge predictor with an effective ridge larger than the nominal one, with an explicit bound of order one over the number of features (Theorem 4.1).
- Shows that in the ridgeless overparameterized regime, with at least as many features as data points, the average ridgeless random-features predictor equals the ridgeless kernel-ridge predictor exactly, so the difference in their losses is the variance of the random-features predictor (Corollary 3.2).
- Gives the effective ridge as the solution of an explicit scalar equation and computes the risk of the average predictor from it, and the variance of the predictor in the proportional regime.

## Limits

The results are about the average predictor over the random features, not about a single draw: the predictor of one realization fluctuates around the kernel-ridge predictor, and the paper bounds its variance. The statements are for a Gaussian random-features model with a fixed kernel and a ridge penalty; the double-descent discussion is a sketch around the interpolation threshold, and the constants are not tracked.