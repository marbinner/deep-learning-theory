---
type: paper
title: "A Pseudo-Likelihood Approach to Linear Regression with Partially Shuffled Data"
authors: ["Martin Slawski", "Guoqing Diao", "Emanuel Ben-David"]
year: 2019
venue: Journal of Computational and Graphical Statistics 30(4), 991–1003
arxiv: "1910.01623"
doi: 10.1080/10618600.2020.1870482
summary: Estimates the regression coefficients, the noise level and the fraction of mismatches in a linear regression with partially shuffled pairs by a two-component mixture pseudo-likelihood, with asymptotic normality at the standard rate.
review: draft
---

## What it shows

- A model of partially shuffled linear regression in which the mismatch indicator of each pair is independent of the data with probability $\alpha_\star$, so the conditional distribution of a mismatched response is the marginal of $y$, giving a two-component Gaussian mixture (Equations 3–5, Section 2).
- Asymptotic normality of the pseudo-likelihood estimator of $(\beta^\star, \sigma_\star^2, \alpha_\star)$ at the standard rate $n^{-1/2}$, with consistent estimates of the asymptotic covariance and hence standard errors and confidence intervals (Theorem 1, Section 2).
- An EM scheme for the pseudo-likelihood that scales linearly in $n$ and estimates the noise level and the mismatch fraction in addition to the coefficients (Sections 1 and 3).
- Simulations showing the estimator performs within a factor of about 1.3 of the oracle at a mismatch fraction of 0.1 and within a factor of 3 or higher at 0.6, and that estimation of the mismatch fraction becomes a serious challenge at fractions of 0.6–0.7 (Section 4, Tables 1–2).

> [!notation]
> - $\beta^\star$ — the true regression coefficients of the linear model.
> - $\sigma_\star$ — the noise level: the standard deviation of the additive error of the regression.
> - $\alpha_\star$ — the fraction of mismatched pairs: the probability that the response of a pair comes from a different unit than its predictor.

## Limits

- The mismatch component of the mixture is the marginal distribution of the response: a mismatched pair shares only the distribution of $y$, not any structure tying the two records together (Equation 4, Section 2).
- The zero-mean assumption of (A2) is made for convenience (Section 2, Remark ii).
- The source reports that while in theory an arbitrary constant fraction of mismatches can be tolerated, in practice $\alpha_\star \approx 0.7$ typically constitutes the limit (Section 1).
- The permutation itself is not estimated by a new method; the plug-in approach of [34] can be applied (Section 2, Remark).