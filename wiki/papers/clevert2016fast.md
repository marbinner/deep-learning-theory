---
type: paper
title: "Fast and Accurate Deep Network Learning by Exponential Linear Units (ELUs)"
authors: ["Djork-Arné Clevert", "Thomas Unterthiner", "Sepp Hochreiter"]
year: 2016
venue: "International Conference on Learning Representations (ICLR 2016)"
arxiv: "1511.07289"
summary: "Introduces the exponential linear unit and compares it with rectified, leaky rectified and shifted rectified units on image classification."
review: draft
---

## What it shows

- Defines the exponential linear unit (ELU) with a positive hyperparameter alpha: it is the identity for positive arguments and alpha times (exp(x)-1) for non-positive ones, so that it saturates to minus alpha for negative arguments and its derivative is 1 above zero and f(x)+alpha below it (Section 3, Equation (15)).
- Argues that the negative values push the mean of the activations closer to zero, as batch normalization does but at lower computational cost, and that the saturation gives a noise-robust, non-informative deactivation state unlike leaky and parametrized rectified units (Abstract, Sections 1 and 3).
- Proves two theorems about the unit natural gradient: that its bias-shift correction is an affine transformation of the gradient (Theorem 1), and that it is equivalent to shifting the incoming mean toward zero and scaling the bias unit (Theorem 2), in Section 2.
- Reports that ELU networks with alpha equal to 1.0 have lower mean test error than shifted ReLU, ReLU and leaky ReLU networks on CIFAR-100 (28.75% against 29.35%, 31.56% and 30.59%), that batch normalization improves ReLU and leaky ReLU networks but not ELU networks, and that ELU networks outperform ReLU networks with batch normalization (Section 4.2).
- Reports 6.55% test error on CIFAR-10 and 24.28% on CIFAR-100, the second best and the best result in its table respectively, and on ImageNet a top-5 validation error below 10% for a single centre crop, reaching 20% top-5 error after 160k iterations against 200k for a ReLU network of the same architecture (Sections 4.3 and 4.4).

## Limits

The comparisons are empirical and use alpha equal to 1.0 and the particular convolutional architectures of the paper. The theory is about the bias-shift correction of the unit natural gradient for activations with negative values, not a convergence or generalization guarantee for ELU networks. The paper does not analyse the smoothness, monotonicity or approximation properties of the activation.
