---
type: paper
title: "Minimum $\ell_{1}$-norm interpolators: Precise asymptotics and multiple descent"
authors: [Yue Li, Yuting Wei]
year: 2021
venue: "arXiv preprint"
arxiv: "2110.09502"
summary: Characterises the asymptotic risk of the minimum l1-norm interpolator in sparse linear regression under Gaussian design and proves that the risk curve can have several alternating phases of ascent and descent.
review: draft
---

## What it shows

- Gives an exact asymptotic characterisation of the out-of-sample risk of the minimum $\ell_1$-norm interpolator in a sparse linear model with Gaussian design, Gaussian noise and a sparsity level proportional to the number of features.
- Proves that, in the overparameterized regime and for a small enough sparsity ratio, the risk decreases, then increases, then decreases again as the number of features per sample grows; together with the underparameterized part this gives the triple descent.
- Shows that the risk approaches that of the zero estimator as the overparameterized ratio tends to infinity, and that the curve depends on the sparsity ratio in a way the minimum $\ell_2$-norm interpolator does not.

## Limits

The results are asymptotic, with the number of samples and the number of features growing together, and are stated for a Gaussian design with i.i.d. Gaussian noise and a linear sparsity model. They do not cover networks or non-Gaussian designs.
