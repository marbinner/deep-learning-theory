---
type: paper
title: "On the Convergence of Adam and Beyond"
authors: [Sashank J. Reddi, Satyen Kale, Sanjiv Kumar]
year: 2018
venue: International Conference on Learning Representations (ICLR)
arxiv: "1904.09237"
summary: Shows that Adam can fail to converge even on a simple convex problem, and proposes AMSGrad, which keeps the maximum of past second-moment estimates and comes with a regret bound.
review: draft
---

## What it shows

- Gives an explicit online convex optimization problem in which Adam has non-zero average regret, and proves that it does for any constant decay rates with the decay rate of the gradient below the square root of the decay rate of its square (Theorems 1 and 2); for the same constant decay rates it gives a stochastic convex problem in which Adam does not converge to the optimum (Theorem 3).
- Proposes [[AMSGrad]], which keeps the maximum of all past averages of the squared gradient and normalizes the running average of the gradient by it, so that the step size is non-increasing (Section 4, Algorithm 2).
- Proves for AMSGrad a regret bound (Theorem 4) under a step size that falls as the inverse square root of the step, a sequence of decay rates of the gradient that does not increase and starts below the square root of the decay rate of the squared gradient, a bounded feasible set and bounded gradients; the proof states that the regret is then of order the square root of the number of steps, and Corollary 1 gives the bound when the decay rates fall geometrically.
- Compares Adam and AMSGrad on a synthetic one-dimensional convex problem, on logistic regression and a one-hidden-layer network on MNIST, and on Cifarnet on CIFAR-10 (Section 5).

## Limits

The convergence analysis is for online convex optimization with a bounded feasible set and bounded gradients, not for the nonconvex training of a deep network. The experiments are described by the authors as preliminary.
