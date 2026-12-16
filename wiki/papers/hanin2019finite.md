---
type: paper
title: "Finite Depth and Width Corrections to the Neural Tangent Kernel"
authors: ["Boris Hanin", "Mihai Nica"]
year: 2019
arxiv: "1909.05989"
summary: "Proves finite depth and width corrections for the mean and variance of the neural tangent kernel of a random ReLU network, and shows that its mean first SGD update is exponential in the depth-to-width ratio."
review: draft
---

## What it shows

- For a fully connected ReLU network with zero biases and a symmetric unit-variance initialization with finite fourth moment, Theorem 1 gives the mean and second moment of the on-diagonal neural tangent kernel at a fixed input at initialization. When all hidden widths equal a common width, the ratio of the second moment to the squared mean is exponential in the depth-to-width ratio, so the kernel does not converge to a constant in the double-scaling limit with that ratio bounded away from zero and infinity.
- Under the square loss, Theorem 2 gives the mean of the change of the on-diagonal neural tangent kernel after one SGD step with a batch of size one. When all hidden widths equal a common width and the input dimension is proportional to the depth, with the depth-to-width ratio bounded away from zero and infinity, the ratio of the expected update to the initial mean is of order $\frac{L^2}{m d}\exp(5L/m)$, so the average update is of the same order of magnitude as the kernel.

## Limits

The results are for fully connected ReLU networks at initialization and the first SGD step, not for the whole training trajectory. They assume a symmetric initialization with a density, unit variance and finite fourth moment, zero biases and a linear output layer; they do not treat convolutional or residual architectures.
