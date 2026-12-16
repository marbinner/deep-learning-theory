---
type: paper
title: "Gradients without Backpropagation"
authors: [Atılım Güneş Baydin, Barak A. Pearlmutter, Don Syme, Frank Wood, Philip Torr]
year: 2022
venue: "arXiv preprint arXiv:2202.08587"
arxiv: "2202.08587"
summary: Defines the forward gradient, an unbiased gradient estimator computed from one forward-mode directional derivative, and tests forward-gradient descent on small networks.
review: draft
---

## What it shows

- Defines the forward gradient as an estimator of the gradient built from a directional derivative along a random perturbation direction whose components are independent with zero mean and unit variance, computed with one forward-mode pass (Section 3.1, Definition 1; see [[Forward gradient]]).
- Proves that the forward gradient is an unbiased estimator of the gradient under the independence, zero-mean and unit-variance conditions on the perturbation (Section 3.2, Theorem 1).
- Uses the estimator in forward-gradient descent and reports on MNIST that it trains multinomial logistic regression, a three-layer fully connected network with ReLU units and a convolutional network, with the ratio of forward-gradient to backpropagation runtime below $0.6$ for the fully connected models and $0.649$ for the convolutional model.
- Measures the runtime overhead as a function of depth up to 100 layers: the ratio of forward-gradient to backpropagation runtime stays below $0.6$ up to ten layers and goes slightly over $0.8$ at 100 layers, with almost no difference in memory consumption (Section 5.6).

## Limits

The paper proves unbiasedness but no convergence rate for training nonlinear networks. The experiments are small-scale image-classification runs, and the runtime comparisons depend on the automatic-differentiation implementation used.
