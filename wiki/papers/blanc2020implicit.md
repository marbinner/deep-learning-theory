---
type: paper
title: "Implicit regularization for deep neural networks driven by an Ornstein-Uhlenbeck like process"
authors: [Guy Blanc, Neha Gupta, Gregory Valiant, Paul Valiant]
year: 2020
venue: "Proceedings of the 33rd Conference on Learning Theory (COLT 2020), PMLR 125:483-513"
arxiv: "1904.09080"
url: "https://proceedings.mlr.press/v125/blanc20a.html"
summary: Characterizes the zero-training-error solutions that SGD with independent label noise repels, near any such solution, by the gradient of the summed squared norm of the model's parameter gradient.
review: draft
---

## What it shows

- For a deep network of any width, depth and smooth activation, trained by SGD on the squared loss with independent bounded label noise of unit variance, a zero-training-error parameter vector is non-repellent when the regularizer $\frac{1}{n}\sum_{i=1}^{n}\lVert\nabla_{\theta}f(x_i;\theta)\rVert^{2}$ has zero gradient in the directions that preserve zero training error; it is strongly repellent when the regularizer has a nonzero gradient along the zero-error manifold, and then the dynamics leave the point at a distance of order $\eta^{0.4}$ and lower the regularizer by the same order (Theorem 1, with Definitions 1 and 2).
- The paper interprets the regularizer in three settings: matrix sensing, where it becomes the nuclear norm and, by an argument the paper calls intuitive and works out only in expectation over the measurement matrices, tends to drive recovery of a low-rank matrix; two-layer ReLU networks on one-dimensional data, where it favors interpolations with the fewest changes of convexity (Theorem 2); and two-layer tanh or logistic networks on one training point, where it favors sparse models (Theorem 3).

## Limits

- The result is local, near a parameter vector with zero training error, and holds for a sufficiently small learning rate.
- It assumes the squared loss, label noise of unit variance added independently at each step, and bounded derivatives of the model up to third order.
- It characterizes which zero-error points the dynamics leave or stay near; it does not prove convergence to a particular minimizer of the regularizer.
- The three settings are worked examples of the regularizer, not experiments on standard image-classification networks.