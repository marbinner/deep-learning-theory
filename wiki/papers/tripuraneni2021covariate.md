---
type: paper
title: "Covariate Shift in High-Dimensional Random Feature Regression"
authors: [Nilesh Tripuraneni, Ben Adlam, Jeffrey Pennington]
year: 2021
venue: arXiv preprint
arxiv: "2111.08234"
summary: Computes the exact high-dimensional test error of random feature regression under a covariate shift, orders shifts by hardness, and proves a linear relation between in-distribution and out-of-distribution error.
review: draft
---

## What it shows

- Computes the limiting test error, bias and variance of random feature ridge regression on Gaussian covariates when the test covariates have a different covariance from the training covariates, in the limit where the sample size, the input dimension and the number of features grow in proportion (Theorem 5.3).
- Introduces a partial order on covariate shifts, called shift strength, that compares two test distributions with the same training distribution (Definition 4.1). When the training and test covariances have equal trace, a harder shift increases the bias, and increases the total test error if the label noise is below a constant that depends on the activation (Corollary 5.8).
- Proves that overparameterized models are more robust: when $\xi \le 1$, which Assumption 4 makes automatic, the bias is nonincreasing in the overparameterization ratio, and in the ridgeless overparameterized regime so are the variance and the gap between shifted and unshifted error (Propositions 5.10, 5.11 and 5.12; Proposition 5.12 also needs `1 ≤ ζ_2/ζ_1 ≤ η_2/η_1`, which Assumption 4 likewise makes automatic).
- Proves that in the ridgeless, overparameterized limit the out-of-distribution error is an affine function of the in-distribution error as the number of features varies, with slope at least one for a harder shift and at most one for an easier one, under the scale conditions of Proposition 5.13 that Assumption 4 makes automatic (Proposition 5.13 and Remark 5.14).
- In the limit of infinite overparameterization the optimal ridge penalty does not depend on the shift, and the characteristic double-descent peak disappears when the penalty is tuned on the shifted distribution (Proposition 6.1 and Figure 3).

## Limits

- The covariates are multivariate Gaussian and the target is linear in them, with isotropic coefficient vector and additive noise. The random features have a fixed first layer, so the model does not learn features.
- The order on shifts is a sufficient condition and is not complete: shifts whose overlap coefficients are not monotone in the eigenvalue can be ordered differently by different models (Section 7.1).
- The small-label-noise condition in Corollary 5.8 is necessary: for larger noise the total error of an easier shift can exceed that of a harder one (Section 7.2).
- The results are limits in which the sizes grow in proportion, and the paper reports them as explanations of behaviour observed in deep networks rather than as theorems about deep networks.

> [!notation]
> - $\xi$ — the overall scale mismatch between the training and the test covariance matrices, which equals $1$ under Assumption 4.