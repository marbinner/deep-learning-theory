---
type: paper
title: "Asymptotics of Bayesian Uncertainty Estimation in Random Features Regression"
authors: [Youngsoo Baek, Samuel I. Berchuck, Sayan Mukherjee]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2306.03783"
doi: 10.52202/075280-1745
summary: Gives exact high-dimensional limits for the posterior predictive variance and the credible sets of a Bayesian linear model with random features, and compares the width of the credible ball with the true risk.
review: draft
---

## What it shows

- Derives, in the proportional limit and under three assumptions on the source and the noise, exact limits for the posterior predictive variance of a Bayesian linear model whose features are random.
- Shows that when the penalty on the coefficients goes to zero and the feature-to-input and sample-to-input ratios are equal, the limit of the posterior predictive variance has no peak near the interpolation threshold, while the ridge risk does.
- Compares the credible ball of the posterior with the true risk, and reports that in the low noise regime the credible ball can be much wider than the true risk, and that the two agree when the number of samples grows much faster than the model dimensions.

## Limits

- The setting is a linear model with random features, not a trained network, and the limits are the fixed point of a scalar equation whose existence and uniqueness the assumptions give.
- The two assumptions on the source are moment conditions whose constants the limit depends on; the paper does not treat a source that is a trained network.
