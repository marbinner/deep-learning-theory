---
type: paper
title: "The Anisotropic Noise in Stochastic Gradient Descent: Its Behavior of Escaping from Sharp Minima and Regularization Effects"
authors: [Zhanxing Zhu, Jingfeng Wu, Bing Yu, Lei Wu, Jinwen Ma]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML 2019), PMLR 97:7654-7663"
arxiv: "1803.00195"
summary: Derives an escaping-efficiency indicator for gradient descent with unbiased noise, shows that noise aligned with an ill-conditioned Hessian leaves sharp minima faster than isotropic noise, and tests this in networks.
review: draft
---

## What it shows

- Defines the escaping efficiency of a minimum under gradient descent with unbiased noise as the expected increase of the loss after a short time, and writes it as the trace of the product of the Hessian and the noise covariance near a quadratic minimum (Definition 1 and Section 3.1, Eq. (13)).
- Shows that a noise covariance aligned with an ill-conditioned Hessian gives an escaping efficiency larger than an isotropic covariance of the same trace by a factor of order `a D^(2d-1)` with `d > 1/2`, in the paper's notation (Proposition 1).
- Argues that the gradient noise covariance of SGD is aligned with the Hessian near minima, via Fisher information and a one-hidden-layer network with fixed output layer (Propositions 2 and 3, Section 4).
- Reports experiments on a two-dimensional two-basin objective and on one-hidden-layer networks that measure the escaping-efficiency indicator, and on Fashion-MNIST with a small LeNet-like network and on SVHN and CIFAR-10 with VGG-11, where SGD and Hessian-aligned noise leave a sharp minimum found by gradient descent while isotropic noise stays near it (Section 5).

## Limits

- The escaping-efficiency statements are local, for a quadratic approximation of the loss, a positive-definite Hessian and a constant diffusion covariance; the source's one-hidden-layer alignment statements are for binary classification with squared loss and a thresholded piecewise-linear activation.
- The paper's general alignment argument near the true parameter uses Fisher information and an asymptotic approximation, and its experiments on deep networks measure an empirical indicator on one architecture and dataset per experiment rather than proving the noise covariance equals the Hessian.
- The paper does not prove that reaching a flatter minimum improves generalization; it observes lower expected sharpness together with higher test accuracy in its experiments.
