---
type: paper
title: "Provable Convergence of Nesterov's Accelerated Gradient Method for Over-Parameterized Neural Networks"
authors: [Xin Liu, Zhisong Pan, Wei Tao]
year: 2022
venue: "arXiv preprint, arXiv:2107.01832"
arxiv: "2107.01832"
summary: Proves that Nesterov's accelerated gradient trains an over-parameterized two-layer ReLU network at a linear rate whose dependence on the condition number is a square root.
review: draft
---

## What it shows

- For a two-layer fully connected ReLU network with a fixed randomly initialized output layer, trained on the squared loss by Nesterov's accelerated gradient method (NAG), the training residual decays linearly at rate $(1-\frac{1}{2\sqrt{\kappa}})^t$, with $\kappa$ the condition number of the limiting neural tangent kernel matrix, up to constants that depend on the condition number (Theorem 1).
- The required width is $\Omega(\lambda_{\min}^{-2}n^4\kappa^2\log^3(n/\delta))$, where $\lambda_{\min}$ is the smallest eigenvalue of the limiting neural tangent kernel matrix and $n$ the number of training inputs; with probability at least $1-\delta$ over the random initialization.
- The paper reproduces the setting of heavy ball (HB) in its Table 1, whose rate $(1-\frac{1}{4\sqrt{\kappa}})^t$ is proved in Wang, Lin and Abernethy (2021) and quoted there, not proved in this paper; the paper compares both with the $(1-\Theta(1/\kappa))^t$ rate of gradient descent, so NAG and HB improve the condition-number dependence over gradient descent by a square root.
- The parameters stay within $O(1/\sqrt{m})$ of their initialization, so the network stays in its linearization: the theorem also bounds the distance traveled.
- Experiments on FMNIST, MNIST, CIFAR10 and three UCI regression datasets with width 20,000 find NAG converges faster than gradient descent on all six, and comparable to or better than heavy ball.

> [!notation]
> - $\kappa$ — the condition number of the limiting neural tangent kernel matrix, up to affine constants.
> - $\delta$ — the failure probability; the bound holds with probability at least $1-\delta$.

## Limits

- The result is for one architecture (two-layer fully connected ReLU), a fixed random output layer, the squared loss, deterministic full-batch training and a specific width bound; it is not a statement about deep networks or stochastic training.
- The condition number is that of the neural tangent kernel matrix at initialization, which for this architecture is a fixed function of the inputs and does not depend on the labels or the target.
- The HB rate quoted in its table is proved in an earlier paper (Wang, Lin and Abernethy 2021), not here; this paper proves only the NAG rate and reproduces the HB setting.