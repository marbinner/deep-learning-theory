---
type: paper
title: "Cold Posteriors and Aleatoric Uncertainty"
authors: [Ben Adlam, Jasper Snoek, Samuel L. Smith]
year: 2020
venue: "ICML Workshop on Uncertainty and Robustness in Deep Learning (2020)"
arxiv: "2008.00029"
summary: "Argues that standard priors in Bayesian neural networks can overestimate aleatoric uncertainty on curated benchmarks and shows cold posteriors for Gaussian process classification and regression."
review: draft
---

## What it shows

- Replicates the cold posterior effect in CIFAR-10 classification with a neural network Gaussian process: temperatures below one improve both test log-likelihood and top-1 accuracy (Section 2, Figure 1).
- In the categorical Gaussian process classifier, lowering the temperature reduces the implied aleatoric uncertainty, measured by the probability that two labels drawn at the same input differ (Section 2, Figure 2).
- In Gaussian process regression with Gaussian observation noise, tempering scales the predictive variance by the temperature while leaving the predictive mean unchanged, which is equivalent to scaling the kernel and observation noise variance by the temperature; on a synthetic one-dimensional problem, overestimating the noise variance makes the test log-likelihood optimal below temperature one, underestimating it above one, and estimating it correctly at one (Section 3, Figure 3).
- Argues that standard network priors derived from initialization schemes can imply high aleatoric uncertainty on datasets such as MNIST and CIFAR-10 whose labels are carefully curated.

## Limits

- The classification experiment uses elliptical slice sampling for an intractable Gaussian process posterior, so inference there is not exact.
- The exact equivalence between tempering and a modified prior is derived for Gaussian process regression; the paper notes it does not hold directly for classification.
- The paper offers an interpretation and a partial mechanism rather than a complete explanation of the cold posterior effect in deep networks.
