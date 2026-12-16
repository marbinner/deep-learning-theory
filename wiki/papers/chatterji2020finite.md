---
type: paper
title: "Finite-sample Analysis of Interpolating Linear Classifiers in the Overparameterized Regime"
authors: [Niladri S. Chatterji, Philip M. Long]
year: 2020
venue: arXiv preprint
arxiv: "2004.12019"
summary: Bounds the population risk of the maximum-margin linear classifier trained on noisy data, showing that with sufficient over-parameterization it achieves nearly optimal population risk even though it interpolates mislabelled examples.
review: draft
---

## What it shows

- Proves bounds on the population risk of the maximum-margin algorithm for two-class linear classification on random data with misclassification noise chosen by an adversary subject to a limit on the fraction of corrupted labels (Abstract).
- Shows that, with sufficient over-parameterization, the maximum-margin classifier trained on noisy data can achieve nearly optimal population risk: the bounds cover the case in which the class-conditional clean distributions are standard normals (Abstract).
- Assumes, following the prior literature it analyses, that the maximum-margin algorithm is the limit of gradient descent on the logistic loss as the training error goes to zero (Abstract).

## Limits

The bounds are for the maximum-margin classifier on linear models with a sub-Gaussian mixture of two Gaussians and misclassification noise; the paper says nothing about adversarial perturbations or about deep networks. The arXiv record of the paper lists no journal reference; this note is the setting the adversarial-training risk bounds of [[chen2021benign]] extend.
