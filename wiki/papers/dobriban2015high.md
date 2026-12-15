---
type: paper
title: "High-Dimensional Asymptotics of Prediction: Ridge Regression and Classification"
authors: [Edgar Dobriban, Stefan Wager]
year: 2018
venue: The Annals of Statistics 46(1), 247–279
doi: 10.1214/17-AOS1549
arxiv: "1507.03003"
summary: Derives explicit almost-sure limits for the predictive risk of ridge regression and regularized discriminant analysis in high dimension with a general feature covariance.
review: draft
---

## What it shows

- Works in the proportional regime where the sample size and the number of features grow together with their ratio converging to a positive constant, with a random design that has i.i.d. entries of mean zero and unit variance multiplied by a deterministic population covariance, and a random isotropic coefficient vector with independent label noise of variance one.
- Computes the limiting predictive risk of ridge regression for every positive penalty, as an explicit function of the signal strength, the aspect ratio, the penalty, and the companion Stieltjes transform of the limiting spectrum and its derivative.
- Identifies the optimal penalty and gives the limiting risk at that penalty, and applies the same trace-functional methods to regularized discriminant analysis and to qualitative regimes of learning.

## Limits

The analysis is asymptotic with the sample size and dimension growing together, assumes i.i.d. design entries with a finite twelfth moment uniformly bounded and a population covariance of bounded operator norm, and describes the limiting predictive risk rather than a non-asymptotic bound.
