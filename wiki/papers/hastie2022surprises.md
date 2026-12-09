---
type: paper
title: "Surprises in high-dimensional ridgeless least squares interpolation"
authors: [Trevor Hastie, Andrea Montanari, Saharon Rosset, Ryan J. Tibshirani]
year: 2022
venue: The Annals of Statistics 50(2), 949–986
arxiv: "1903.08560"
doi: 10.1214/21-AOS2133
summary: Computes the exact asymptotic risk of minimum-norm least squares in high dimension, for linear features and for features from a random one-layer network.
review: draft
---

## What it shows

- Studies minimum $\ell_2$-norm ("ridgeless") interpolation in high-dimensional least squares, in the limit where the number of features and the number of samples grow in proportion.
- Treats two feature models: a linear one, $x_i = \Sigma^{1/2} z_i$ with $z_i$ having independent entries, and a non-linear one, $x_i = \varphi(W z_i)$ with $W$ a random matrix, which is a [[random features model]].

> [!notation]
> - $z_i$ — a random vector with independent entries, from which input $i$ is built.
- Recovers, in a precise quantitative way, several phenomena observed in large-scale neural networks and kernel machines, including the [[double descent]] of the prediction risk and the potential benefits of [[overparameterization]].

## Limits

The results are asymptotic and concern linear regression on fixed or random features: the paper notes that in both of its settings the features are observed and not learned, and that learning them could significantly change some aspects of the behaviour of an interpolator.
