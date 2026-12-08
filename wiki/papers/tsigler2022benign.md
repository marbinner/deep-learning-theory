---
type: paper
title: "Benign overfitting in ridge regression"
authors: [Alexander Tsigler, Peter L. Bartlett]
year: 2023
venue: Journal of Machine Learning Research 24(123), 1–76
arxiv: "2009.14286"
summary: Sharp non-asymptotic bounds on the bias and variance of ridge regression in the overparameterized regime, and conditions under which interpolating noisy data is benign.
review: draft
---

## What it shows

- Gives sharp non-asymptotic upper bounds for the bias and the variance of ridge regression with $n < p$, under an assumption that the Gram matrix of the data after removing the first $k$ eigendirections has a bounded condition number. The bounds separate the first $k$ directions, where the signal is estimated as in ridge regression, from the tail, which acts as an extra penalty.
- Removes the independence assumption of [[bartlett2020benign]]: the data need only be sub-Gaussian after whitening, and the control of the tail is stated as an explicit condition on the condition number of the Gram matrix of the tail.
- Extends the analysis to nonzero and negative ridge penalties. It gives sufficient conditions for the optimal penalty to be negative: small noise, a small signal in the tail, and an abrupt jump in the effective rank.

## Limits

The results concern linear regression with a fixed feature map. They do not treat features that are learned, and the conditions for negative regularization are sufficient but not known to be necessary.
