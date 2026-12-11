---
type: paper
title: "Estimation of Non-Normalized Statistical Models by Score Matching"
authors: [Aapo Hyvärinen]
year: 2005
venue: "Journal of Machine Learning Research, 6:695–709"
url: "https://www.jmlr.org/papers/v6/hyvarinen05a.html"
summary: "Introduces score matching: estimating a non-normalized density model by minimizing the expected squared distance between the model score and the data score, with an objective computable from samples."
review: draft
---

## What it shows

- The **score function** of a density is the gradient of its log-density, and the score of a model does not depend on the model's normalization constant (Section 2).
- **Score matching** estimates the parameters by minimizing the expected squared distance between the model score and the data score, a distance that cannot be computed from samples as it stands (Section 2).
- **Theorem 1** shows that, under differentiability, finite second moments and a vanishing boundary term, this distance equals the expectation over the data of the trace of the model score's Jacobian plus half the squared norm of the model score, up to a constant that does not depend on the parameters (Section 2, Theorem 1; proved in Appendix A).
- **Theorem 2** shows that when the data density is a member of the model, no other parameter gives the same density, and the model density is positive everywhere, the objective is zero only at the true parameter (Section 2).
- **Corollary 3** concludes that the minimizer of the sample objective converges in probability to the true parameter as the sample size grows, if the optimization finds the global minimum (Section 2).
- For a **multivariate Gaussian model** the score matching estimator is exactly the maximum likelihood estimator: the sample mean and the inverse of the sample covariance matrix, for any sample (Section 3.1).
- The method is demonstrated on a basic independent component analysis model and on an overcomplete model for natural images (Sections 3.2 and 3.3).

## Limits

- The paper treats continuous-valued variables over $\mathbb{R}^n$ only, as it says in the Introduction.
- The consistency result assumes the model is well specified and identifiable, its density is positive everywhere, and the optimizer finds the global minimum. The paper notes that in practice this makes the consistency local: it holds if the iteration starts sufficiently close to the true value (Section 2).
- The experiments are a simulation of the independent component analysis model in dimension four and an image model; the paper trains no deep network.
- The paper does not address the cost of the trace of the Jacobian in a high-dimensional model. That cost is the subject of later work ([[song2020sliced]]).