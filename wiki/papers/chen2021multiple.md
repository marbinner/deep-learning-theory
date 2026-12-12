---
type: paper
title: "Multiple Descent: Design Your Own Generalization Curve"
authors: [Lin Chen, Yifei Min, Mikhail Belkin, Amin Karbasi]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2008.01036"
summary: Proves that the risk of linear regression can have an arbitrary number of peaks at prescribed locations above the interpolation threshold, and is non-decreasing below it.
review: draft
---

## What it shows

- In the underparameterized regime, the excess risk of least squares is non-decreasing as a feature is added, whatever the distribution of the data; the increase can be made arbitrarily large by choosing the distribution.
- In the overparameterized regime, for a zero signal and for a Gaussian signal, any prescribed sequence of ascents and descents can be realised by choosing the distribution of each newly revealed feature: a Gaussian feature makes the risk fall and a Gaussian-mixture feature makes it rise.
- The construction makes the number and the locations of the peaks properties of the data distribution and the order in which features are revealed, not of the model family alone.

## Limits

The result is about linear regression with a fixed sample size and the minimum-norm least-squares estimator; it does not concern networks that learn their features. The construction is deliberately chosen and the paper says that complex curves are rarely observed outside such constructions.
