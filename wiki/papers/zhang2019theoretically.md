---
type: paper
title: "Theoretically Principled Trade-off between Robustness and Accuracy"
authors: [Hongyang Zhang, Yaodong Yu, Jiantao Jiao, Eric P. Xing, Laurent El Ghaoui, Michael I. Jordan]
year: 2019
venue: "International Conference on Machine Learning (ICML) 2019"
arxiv: "1901.08573"
summary: Decomposes robust error into natural error and boundary error, proves a tight upper bound through a classification-calibrated surrogate loss, and introduces TRADES.
review: draft
---

## What it shows

- Decomposes the robust classification error of a score function into its natural classification error and its boundary error, the probability that a correctly classified input lies within the perturbation radius of the decision boundary (Eq. (1), Section 2.3).
- Gives a toy distribution on $[0,1]$ with alternating class-conditional probability at the scale of the perturbation radius, on which the Bayes optimal classifier has natural error $0$ and robust error $1$, while the constant classifier has natural and robust error $1/2$ (Eq. (2) and Table 1, Section 2.4).
- Proves that for a classification-calibrated loss the excess robust error over the optimal natural error is at most a non-decreasing transform of the excess surrogate risk plus the probability of a correctly classified input lying near the decision boundary, and that this bound is tight uniformly over distributions and measurable predictors (Theorems 3.1 and 3.2, Section 3).
- Introduces TRADES, which minimizes a surrogate loss together with a worst-case surrogate penalty between the scores of an input and its perturbed copy, and reports robust accuracies on MNIST, CIFAR-10 and the NeurIPS 2018 Adversarial Vision Challenge (Sections 4 and 5).

## Limits

The two-sided theoretical results are about the population errors of an arbitrary measurable score function and the chosen surrogate loss, not about a learning algorithm; the authors say extending the analysis to finite samples is left for future work (Section 3.1, footnote 1). The toy distribution is constructed to show that a trade-off can occur. The experiments are on MNIST, CIFAR-10 and Tiny ImageNet with convolutional and residual networks; robust test accuracy is estimated with projected gradient descent attacks on MNIST and CIFAR-10, and with black-box untargeted attacks from the top-5 competition submissions on Tiny ImageNet.
