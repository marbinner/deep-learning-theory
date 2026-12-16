---
type: paper
title: "Adversarial Risk via Optimal Transport and Optimal Couplings"
authors: [Muni Sreenivas Pydi, Varun Jog]
year: 2020
venue: "International Conference on Machine Learning (ICML) 2020"
arxiv: "1912.02794"
summary: Characterizes the optimal adversarial risk of binary classification with 0-1 loss as an optimal transport cost between the class-conditional distributions, and derives optimal couplings and classifiers for several families of distributions.
review: draft
---

## What it shows

- Defines a transport cost between two distributions as the least probability that a coupled pair is at distance more than twice the perturbation radius, and proves that for balanced binary classification with 0-1 loss the optimal adversarial risk is completely determined by this cost between the class-conditional distributions (Definition 1 and Theorem 2, Section 3).
- Derives a lower bound on the optimal adversarial risk in terms of the Wasserstein distance of order $s$ between the class conditionals for every $s\ge 1$, and proves that for class-conditional distributions on a bounded support the optimal adversarial risk is $1/2$ exactly when the infinity-Wasserstein distance between the class conditionals is at most twice the radius (Corollary 3.1 and Theorem 3).
- Computes optimal couplings and the optimal adversarial risk and classifiers for univariate Gaussians, Gaussians with arbitrary means and variances, uniform distributions and triangular distributions (Theorems 5 to 10, Section 4). For equal-variance Gaussians the optimal classifier changes from the midpoint halfspace to a constant classifier once the radius reaches half the separation between the means (Theorem 5).
- Extends the bounds to convex and Lipschitz losses, giving lower bounds in terms of input gradients and an upper bound in terms of a Lipschitz constant (Theorems 11 to 14, Section 5).
- Computes the optimal adversarial risk lower bounds for MNIST, Fashion-MNIST, CIFAR-10 and SVHN class pairs and for Gaussian mixtures centered at their empirical points (Section 6).

## Limits

The exact characterization is for binary classification with 0-1 loss and balanced class priors; the authors say multiclass classification and a general coupling strategy for arbitrary distributions are open (Section 7). The bounds for general loss functions need convexity and Lipschitz assumptions and the authors report that they are not particularly tight. The empirical computations use finite samples from the classes and give lower bounds on the optimal risk.

> [!notation]
> - $s$ — the order of the Wasserstein distance, at least one.
