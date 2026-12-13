---
type: paper
title: "Neural Tangent Kernel: Convergence and Generalization in Neural Networks"
authors: ["Arthur Jacot", "Franck Gabriel", "Clément Hongler"]
year: 2018
venue: "Advances in neural information processing systems 31 (NeurIPS 2018), pp. 8571-8580"
arxiv: "1806.07572"
summary: Introduces the neural tangent kernel and proves that, in the infinite-width limit, gradient descent on a fully connected network is kernel gradient descent with a fixed kernel.
review: draft
---

## What it shows

- The output functions of a depth-$L$ fully connected network at initialization tend, as the hidden widths grow, to independent centred Gaussian processes with a covariance given by a recursion (Proposition 1).
- The neural tangent kernel at initialization converges in probability to a deterministic limit, given by a recursion in the depth (Theorem 1).
- In the same limit the kernel stays constant during training, uniformly on a finite time interval, for any training direction whose integral stays stochastically bounded; for gradient descent the network function then follows kernel gradient descent with the limiting kernel (Theorem 2).
- For the squared loss the trajectory is a linear differential equation, and convergence is fastest along the largest kernel principal components of the data; the authors read this as a motivation for early stopping (Section 5).
- For a non-polynomial Lipschitz activation and depth at least two, the limiting kernel restricted to the unit sphere is positive definite (Proposition 2).

## Limits

- The width limit is taken sequentially, one hidden layer at a time (Appendix A); the paper adds that its results could in principle be strengthened to the setting where the smallest hidden width grows. Theorem 2 controls a finite time horizon and assumes that the integral of the training direction stays stochastically bounded.
- The limiting kernel depends on the activation, the depth and the variance of the initialization, but not on the data distribution.
- The numerical experiments use small synthetic data and MNIST; they show the finite-width kernel approaching the limit, and do not test modern architectures.
