---
type: paper
title: "On the impact of predictor geometry on the performance on high-dimensional ridge-regularized generalized robust regression estimators"
authors: [Noureddine El Karoui]
year: 2018
venue: "Probability Theory and Related Fields 170(1-2), 95-175"
doi: "10.1007/s00440-016-0754-9"
summary: "Characterizes the error of ridge-regularized robust regression in high dimension for inputs that are a random length times a vector with concentration, and shows that the law of the length matters."
review: draft
---

## What it shows

- Regression with a convex loss and a ridge penalty, with a number of parameters in proportion to the number of examples.
- An input is a random number times a vector that satisfies a concentration inequality. Such inputs are called elliptical.
- Theorem 2.1: the distance of the estimator from the truth tends to a deterministic limit, which solves a system of two equations. The law of the random number is in the system.
- So two input laws with the same covariance matrix can give different errors in high dimension.

## Limits

- It is about minimizers and not about training.
- The loss is convex and the model is linear.
- This note follows the preprint that the author published as a technical report. The journal version was not compared.
