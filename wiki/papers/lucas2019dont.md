---
type: paper
title: "Don't Blame the ELBO! A Linear VAE Perspective on Posterior Collapse"
authors: [James Lucas, George Tucker, Roger Grosse, Mohammad Norouzi]
year: 2019
venue: "NeurIPS 2019"
arxiv: "1911.02469"
summary: "Shows that linear VAEs reduce to probabilistic PCA, where posterior collapse can be a local maximum caused by observation noise, and that the ELBO adds no spurious local maxima."
review: draft
---

## What it shows

- Probabilistic PCA has stationary points with some decoder columns zero, which correspond to posterior collapse; the observation variance controls their stability, and large variance can make a collapsed stationary point a local maximum of the log marginal likelihood (Section 4.1, Appendix A).
- A linear VAE with Gaussian decoder and a diagonal Gaussian encoder (with an input-independent diagonal covariance) reaches the same global optimum as probabilistic PCA (Lemma 1), with scaled principal components as the decoder columns (Corollary 1).
- The ELBO of this linear VAE introduces no additional local maxima relative to the probabilistic PCA log marginal likelihood (Theorem 1); any extra stationary point of the bound is a saddle point (Section 4.2 and Appendix C).
- In deep nonlinear Gaussian VAEs on MNIST and CelebA, large initial observation variance is associated with posterior collapse even when the variance is learned, and KL annealing gives only temporary relief when the observation variance is fixed (Section 6.2 and Appendix E, Figure 7).

## Limits

The theorems are for the linear Gaussian VAE with a Gaussian observation model and a diagonal Gaussian posterior whose covariance is not amortized per input. The deep nonlinear experiments are observations on MNIST and CelebA (Section 6.2); the source says that with a linear decoder and a nonlinear encoder, Corollary 1 and Theorem 1 no longer hold in general and new stationary points may be introduced (Section 6.1). The paper distinguishes its view from methods that modify the objective; it does not claim that fixing the observation noise removes collapse in every deep model.
