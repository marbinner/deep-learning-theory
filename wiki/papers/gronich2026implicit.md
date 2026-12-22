---
type: paper
title: "The Implicit Bias of Adam and Muon on Smooth Homogeneous Neural Networks"
authors: ["Eitan Gronich", "Gal Vardi"]
year: 2026
venue: "arXiv preprint"
arxiv: "2602.16340"
summary: Proves that Adam, Muon and momentum steepest descent, if they converge in direction on a smooth homogeneous network, converge to the direction of a stationary point of the maximum-margin problem in a norm that belongs to the optimizer.
review: draft
---

## What it shows

- Setting: binary classification of a fixed training set by a network that is homogeneous in its parameters, with the exponential loss, the logistic loss or a similar one, and with every optimizer in the limit of infinitesimal steps. Muon means exact orthogonalization of the momentum, and Adam has no stability constant (Section 2).
- Normalized steepest descent in any norm: once the training loss is small, every limit point of the normalized parameters is the direction of a Karush–Kuhn–Tucker point of the maximum-margin problem in that norm (Theorem 3.1). The paper says that this theorem follows from earlier work by a change of time.
- Momentum steepest descent: if the normalized parameters converge to a direction of positive margin, that direction is a Karush–Kuhn–Tucker point of the problem in the norm of the method (Theorem 3.2). Muon is the case of the largest spectral norm over the weight matrices (Corollary 3.3), and Signum the case of the $\ell_\infty$ norm.
- Adam: under the same assumption, a non-increasing learning rate and an average of the squared gradient that is at least as slow as that of the gradient, the norm is $\ell_\infty$ (Theorem 3.5). For Muon on the matrices together with Adam on the other parameters it is the larger of the two norms, weighted by the ratio of the two learning rates (Theorem 3.6).
- Experiments on 2,048 MNIST digits with two-layer networks and on 4,096 CIFAR-10 images with a small convolutional network, trained to a loss of $10^{-8}$: in each norm the largest margin belongs to an optimizer of that norm. In the $\ell_\infty$ norm, which Signum and Adam share, Signum has the larger one (Section 6 and Appendix D).

## Limits

- The theorems on Muon and Adam assume that the direction converges and that its margin is positive. The paper names a proof of this convergence as an open question. It shows for its runs on MNIST that the direction hardly moves in the second half of training.
- All theorems are about the limit of infinite time. None of them bounds the time that Muon or Adam needs.
- The learning rate has to vanish faster than the power $t^{1/L-1}$, where $L$ is the order of homogeneity, while its integral over time stays infinite. A constant learning rate is not covered.
- The network has to be continuously differentiable in its parameters, which excludes ReLU. The paper extends the theorems to networks that are not, if the normalized gradients of the outputs converge, and reports that this condition appears to fail in its own ReLU runs (Section 4).
- A Karush–Kuhn–Tucker point is a point where the first-order conditions hold. For a network it need not have the largest margin.
- The paper measures margins and no test error.
