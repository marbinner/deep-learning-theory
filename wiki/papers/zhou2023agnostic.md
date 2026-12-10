---
type: paper
title: "An Agnostic View on the Cost of Overfitting in (Kernel) Ridge Regression"
authors: [Lijia Zhou, James B. Simon, Gal Vardi, Nathan Srebro]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2306.13185"
summary: Bounds the multiplicative cost of ridgeless overfitting over optimally tuned ridge by the overfitting coefficient of the omniscient risk estimate, and characterizes when that cost vanishes by the effective ranks of the spectrum.
review: draft
---

## What it shows

- Defines the cost of overfitting as the ratio of the risk of the ridgeless fit to the risk of the optimally tuned ridge fit, and bounds it by the overfitting coefficient of the omniscient risk estimate, for any target function, including ones with unbounded RKHS norm (Theorem 1).
- Bounds the overfitting coefficient by the effective ranks of the covariance spectrum, finite-sample, and gives a necessary and sufficient condition for it to tend to one (Theorem 2, Corollary 1).
- Gives a taxonomy of overfitting into benign, tempered and catastrophic in terms of the limit of the ratio of the index to the first effective rank as the index grows, resolving an open problem of Mallinar et al. (2022) (Theorem 6).
- Applies the analysis to inner-product kernels in the polynomial regime, recovering a multiple-descent curve (Theorem 7).

## Limits

The bounds are proved about the omniscient risk estimate, which the paper writes with an approximate sign and treats as an equivalence; the estimate is known to be exact in an asymptotic limit in which the sample size and the number of eigenmodes in a given eigenvalue range grow proportionally. The Gaussian design ansatz (Assumption 1) is assumed, not proved. The taxonomy of Theorem 6 assumes a spectrum that is fixed as the sample size grows and has infinitely many non-zero eigenvalues.