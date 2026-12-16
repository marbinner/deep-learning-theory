---
type: paper
title: "A Random Matrix Theory of Masked Self-Supervised Regression"
authors:
  - "Arie Wortsman Zurich"
  - "Federica Gerace"
  - "Bruno Loureiro"
  - "Yue M. Lu"
year: 2026
venue: "arXiv preprint"
arxiv: "2601.23208"
summary: "Analyzes masked self-supervised ridge regression in the proportional regime and characterizes when its matrix-valued predictor beats or trails PCA."
review: draft
---

> [!notation]
> - $\alpha$ — the sample complexity $n/d$, fixed as $n,d\to\infty$.
> - $\rho$ — the correlation parameter of the autoregressive covariance.
> - $\gamma$ — the fraction of the dimension used as the number of PCA directions, $p/d$.

## What it shows

- Formulates self-supervised ridge regression (SSR) as predicting each coordinate of a vector from the others without using the coordinate itself, aggregates the coordinate-wise ridge estimators into a zero-diagonal matrix predictor (Eq. (2.1)–(2.2)), and studies its total reconstruction risk on new data (Eq. (2.3)).
- Shows that the best zero-diagonal linear predictor has a nonzero approximation error even with infinite data (Lemma 3.2), expresses the predictor through the resolvent of the sample covariance (Lemma 3.1), and gives asymptotic limits in probability for the generalization error (Theorem 1) and training error (Theorem 2) as $n,d\to\infty$ at fixed $n/d\to\alpha$.
- Gives a deterministic equivalent for the spectrum of the SSR matrix (Theorem 3) and characterizes its behavior for diagonal covariance in the ridgeless limit (Corollary 1), and a BBP-type transition of the top eigenvalue at the same signal strength as the sample covariance for the spiked covariance model (Proposition 1).
- Shows that in the infinite-data limit on the single-spike covariance model PCA with any number of directions has strictly smaller generalization error than SSR (Lemma 4.1), whereas for an autoregressive Toeplitz covariance with fixed correlation $\rho\in(0,1)$, SSR has strictly smaller population error than PCA with a fraction $\gamma$ of the coordinates as directions unless $\gamma$ exceeds an explicit threshold increasing in $\rho$ (Proposition 2).
- Illustrates the asymptotic formulas, spectral density and the PCA/SSR comparison on synthetic Gaussian data with spiked, Toeplitz and AR(1) covariances (Figures 1–6).

## Limits

- The main non-asymptotic-free results are limits in the proportional regime $n,d\to\infty$ with $n/d\to\alpha$, for a factor model with population covariance $\Sigma$ and independent centered entries with bounded moments slightly above fourth order; finite-dimensional accuracy is verified numerically.
- The PCA comparison in Lemma 4.1 and Proposition 2 is in the infinite-data population limit; the paper's numerical comparison at finite $n$ is separate and does not change the direction of the proved inequalities.
- The linear predictor with a zero diagonal is a simplified masked objective: each coordinate is predicted by a separate linear predictor, not by a shared nonlinear encoder-decoder; the source relates it to a single layer of factored self-attention and to masked language modelling.
