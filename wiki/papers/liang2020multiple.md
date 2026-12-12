---
type: paper
title: "On the Multiple Descent of Minimum-Norm Interpolants and Restricted Lower Isometry of Kernels"
authors: [Tengyuan Liang, Alexander Rakhlin, Xiyu Zhai]
year: 2020
venue: "Proceedings of the 33rd Conference on Learning Theory (COLT 2020), PMLR 125:2683-2711"
arxiv: "1908.10292"
summary: Proves risk upper bounds of multiple-descent shape for minimum-norm interpolants in reproducing kernel Hilbert spaces when the input dimension grows as a power of the sample size, and reports simulations with several peaks.
review: draft
---

## What it shows

- Studies the minimum-norm interpolant in a reproducing kernel Hilbert space, also called kernel ridgeless regression, for an inner-product kernel and inputs with independent coordinates.
- Proves that when the input dimension grows as a fixed power of the sample size, with the power between zero and one, the risk is bounded by a quantity whose exponent alternates with that power, giving the bound a multiple-descent shape with a valley in each interval between two consecutive powers.
- Reports simulations of the variance of the interpolant in which several peaks appear at the locations the theory predicts.

## Limits

The result is an upper bound on the risk, not a matching lower bound: the paper states that proving a lower bound with the multiple-descent behaviour remains open. The simulations are for one sample size and do not establish the asymptotic shape.
