---
type: paper
title: "Distribution-Free Predictive Inference for Regression"
authors: [Jing Lei, Max G'Sell, Alessandro Rinaldo, Ryan J. Tibshirani, Larry Wasserman]
year: 2018
venue: "Journal of the American Statistical Association 113(523), pp. 1094-1111"
arxiv: "1604.04173"
doi: 10.1080/01621459.2017.1307116
summary: "Conformal prediction bands around any estimator of the regression function: full, split and jackknife versions with finite-sample marginal coverage, and consistency of the band under stability assumptions."
review: draft
---

## What it shows

- Section 2.1, Algorithm 1: the full conformal prediction band for a new input, built by retraining the estimator with the candidate label added and comparing its residuals with the residuals of the calibration points.
- Section 2.2, Algorithm 2: split conformal prediction, which trains the estimator on a training sample and calibrates it on a separate sample of the same size, with finite-sample coverage under Assumption A0, which says the examples are i.i.d.
- Section 5, Algorithm 4: rank-one-out conformal inference, a leave-one-out variant of the split method, in which the fitting algorithm is run only twice.
- Section 3.1, Theorem 3.1: under Assumptions A0 (i.i.d. data) and A1 (independent and symmetric noise), and a condition on the density of the noise, the oracle and super oracle bands have similar widths, with a difference proportional to the mean squared estimation error.
- Section 3.2, Theorem 3.2: under Assumptions A0, A1 and A2 (sampling stability), and with the density of $|Y-\widetilde{\mu}(X)|$ bounded away from zero near its $\alpha$ upper quantile, the split conformal band approaches the oracle band, which is centred on the estimator and built from the distribution of its residuals.
- Section 3.3, Theorem 3.4: under Assumptions A0, A1 and A4 (consistency of the base estimator), and a condition on the density of the noise at its $\alpha$ upper quantile, the split conformal band converges to the super oracle band, the quantile band of the true noise around the true regression function, and so has asymptotic conditional coverage.

> [!notation]
> - $\mu(x)$ — the regression function: the conditional mean of the response given the input $x$.
> - $\alpha$ — the miscoverage level: one minus the coverage the band promises.
> - $Y$ — the response: the label to predict, a real number here.

## Limits

- The consistency results of Section 3 assume i.i.d. data and, for the band length, an estimator consistent for the regression function; the coverage guarantee itself needs only the i.i.d. assumption of A0.
- The paper treats regression, with a real-valued response; the extension to classification is not part of it.
- The oracle band is centred on the estimator $\widehat{\mu}_n$ and built from the distribution of its residuals, so it offers only marginal coverage in general; the super oracle band is the one built with the true regression function and the true error distribution, and is the one with conditional coverage and the shortest length. The paper compares, but does not replace, the conformal bands with them.