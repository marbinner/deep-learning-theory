---
type: paper
title: "Revisiting the Volume Hypothesis"
authors: [Ari Pakman, Lior Kreimer, Yakir Berchenko]
year: 2026
venue: "International Conference on Machine Learning (ICML) 2026"
arxiv: "2606.31282"
summary: "Estimates the density of states of binary-weight networks over training and test accuracy and finds that the generalization advantage of gradient descent over random interpolation diminishes as the training set grows."
review: draft
---

## What it shows

- Estimates the joint density of states over training accuracy and test accuracy of binary-weight networks with the Replica Exchange Wang–Landau algorithm, on MNIST and Fashion-MNIST at training set sizes 30, 300 and 600, for three convolutional architectures (Section 4, Table 1, Figure 3).
- Reports that, among interpolating weights, the log density falls rapidly as test accuracy moves away from its maximum, and that the curvature of this density sharpens as the training set grows (Section 5, Figures 3 and 4).
- Reports that the generalization advantage of gradient descent or stochastic gradient descent over random sampling of interpolating weights generally diminishes as the training data size grows (Section 5, Table 2, and Section 6).
- Reports that at small training set sizes stochastic gradient descent reaches atypical regions of parameter space that generalize substantially better than typical random interpolating solutions, while at larger sizes the typical interpolating solution approaches the performance achieved by SGD (Section 6).

## Limits

- The experiments use binary-weight networks with a uniform prior over binary weights, not continuous-weight networks (Section 6).
- The density of states is estimated only over six values of training accuracy near interpolation, from all but five to all training examples classified correctly, and over a 10% window of test accuracy around the estimated maximum (Section 4).
- The study does not measure the probability of individual functions or compare the optimiser probability of functions with the Bayesian posterior over functions across the range of generalisation error.
