---
type: paper
title: "A Geometric Analysis of Neural Collapse with Unconstrained Features"
authors: [Zhihui Zhu, Tianyu Ding, Jinxin Zhou, Xiao Li, Chong You, Jeremias Sulam, Qing Qu]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2105.02375"
summary: Proves that the regularized cross-entropy loss of the unconstrained features model has simplex ETFs as its only global minimizers and no spurious local minima.
review: draft
---

## What it shows

- Studies the unconstrained features model with the cross-entropy loss, weight decay on the classifier, the features and the bias, and balanced classes.
- Proves that when the feature dimension is at least the number of classes, every global minimizer has the classifier's rows of equal norm, the bias constant, every feature of a class equal to a positive multiple of its classifier row, and the normalized classifier forming a simplex ETF (their Theorem 3.1).
- Proves that when the feature dimension is strictly larger than the number of classes, every local minimizer is a global minimizer of that form and every other critical point is a strict saddle point with a negative Hessian eigenvalue (their Theorem 3.2).
- Reports that the four neural-collapse metrics go to zero with ResNet18 on MNIST and CIFAR10 under SGD, Adam and LBFGS (their Figure 3).
- Reports that fixing the last-layer classifier to a simplex ETF, and choosing the feature dimension equal to the number of classes, match the accuracy of ordinary training at lower memory cost (their Section 4.3).

## Limits

The theorems are about the unconstrained features model: the last-layer features are free variables and the layers below are not analysed. Theorem 3.2 requires the feature dimension to be strictly larger than the number of classes. The experiments compare trained networks with the model; they do not prove that the model's landscape is the landscape of a deep network.
