---
type: paper
title: "Laplace Redux – Effortless Bayesian Deep Learning"
authors: [Erik Daxberger, Agustinus Kristiadi, Alexander Immer, Runa Eschenhagen, Matthias Bauer, Philipp Hennig]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.14806"
summary: Reviews the variants of the Laplace approximation, puts them in one library, and benchmarks them against deep ensembles and variational inference on image classification, out-of-distribution detection and distribution shift.
review: draft
---

## What it shows

- Writes the Laplace approximation as a Gaussian at the maximum a posteriori parameters, with the covariance the inverse of a generalized Gauss-Newton matrix, and lists the variants that differ in how that matrix is built and how it is computed.
- Reviews the last-layer variant, in which only the readout of a trained network is given a Laplace posterior.
- Benchmarks the variants on MNIST and CIFAR-10 for calibration, on six datasets for out-of-distribution detection, on the five datasets of the WILDS benchmark for distribution shift and on Permuted-MNIST for continual learning, and reports that the last-layer Laplace approximation is competitive with deep ensembles in distribution and under shift and better calibrated than the maximum a posteriori network, at a negligible overhead over the cost of that network.

## Limits

- The comparisons are experiments on the datasets of the paper; the paper states no bound and no limit theorem for the accuracy of the approximation.
- The generalized Gauss-Newton matrix is a positive semidefinite approximation of the Hessian, so a variant built on it is not the Laplace approximation of the posterior of the source, and the paper reports where a variant cannot be implemented with its backends.