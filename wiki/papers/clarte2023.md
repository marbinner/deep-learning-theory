---
type: paper
title: "On double-descent in uncertainty quantification in overparametrized models"
authors: [Lucas Clarté, Bruno Loureiro, Florent Krzakala, Lenka Zdeborová]
year: 2023
venue: "Proceedings of The 26th International Conference on Artificial Intelligence and Statistics (AISTATS 2023), PMLR 206:7089–7125"
arxiv: "2210.12760"
summary: Computes the exact asymptotic joint distribution of the true class probability and the reported confidence of four classifiers on a random features model, and finds a peak of overconfidence at the interpolation threshold.
review: draft
---

## What it shows

- **An exact asymptotic characterization of confidence** (Theorem 3.1; the test error and the calibration follow in Corollary 3.2): in the proportional high-dimensional limit, for the four binary classifiers of Section 2.1 — the empirical risk classifier, the Bayes-optimal classifier, the empirical Bayes classifier and the Laplace approximation — of a random features model on Gaussian data with a logit teacher, the joint density of the true class probability $f_\star$ and the reported confidence $\hat f_t$ is a bivariate Gaussian in the logit coordinates divided by two derivative factors, so the pair $(f_\star, \hat f_t)$ is asymptotically Gaussian in the logit coordinates, with sufficient statistics given by a system of self-consistent equations. The test error and the calibration at a fixed level $\ell$ follow from the theorem (Corollary 3.2); the expected calibration error is defined separately in the paper (Eq. (10)) and treated in Appendix E.
- **A peak of overconfidence at the interpolation threshold** (Section 3.2, Figure 1): the unregularized max-margin interpolator produces consistently overconfident predictions, and the calibration curve has a maximum around the interpolation threshold, where the confidence becomes completely uncorrelated with the true class probability; optimal regularization does not remove this peak, in contrast with the test error, which becomes monotonic when optimally regularized. Cross-validating on the misclassification error gives the best accuracy but consistently overconfident predictions; cross-validating on the loss gives better-calibrated estimates with a non-monotonic calibration curve that crosses from overconfidence to underconfidence as the model is overparametrized, and maximising the evidence gives better-calibrated estimates with a monotonic calibration curve very close to zero.
- **A trade-off between accuracy and calibration, and a repair by temperature scaling** (Sections 3.2 and 3.3, Figures 1 and 2): temperature scaling of the empirical risk classifier removes the maximum around the interpolation threshold and leaves a calibration around 0.1% at the level $\ell=0.75$, though the empirical Bayes classifier with the evidence-selected penalty remains the best-calibrated estimator of the setting; cross-validating on the misclassification error and then applying temperature scaling gives the estimator with both the best test error and a very good calibration. The Laplace approximation is always less confident than the empirical risk classifier and is an unreliable way to control calibration.

## Limits

The results are exact only in the proportional high-dimensional limit with Gaussian inputs and a logit teacher, on the random features model whose first layer is fixed at initialization; the paper says the analysis extends to every setting in which Gaussian equivalence holds. The calibration it characterizes is the calibration at a fixed confidence level of the binary classifier, not a measurement on a trained deep network, and the paper reports no experiment on a network trained by gradient descent past interpolation.