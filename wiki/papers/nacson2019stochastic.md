---
type: paper
title: "Stochastic Gradient Descent on Separable Data: Exact Convergence with a Fixed Learning Rate"
authors: [Mor Shpigel Nacson, Nathan Srebro, Daniel Soudry]
year: 2019
venue: Proceedings of the Twenty-Second International Conference on Artificial Intelligence and Statistics, PMLR 89:3051-3059
arxiv: "1806.01796"
summary: Proves that stochastic gradient descent with a fixed learning rate drives the loss to zero on separable data, and that its iterates converge in direction to the maximum-margin classifier.
review: draft
---

## What it shows

- On linearly separable data, for a smooth decreasing loss, the norm of the SGD iterates diverges for every learning rate, and with a small enough fixed learning rate the training loss converges to zero.
- With an exponential-tail loss, for almost every separable dataset, the iterates behave as the maximum-margin classifier times the logarithm of the step count, plus a bounded residual, so the direction converges to the maximum-margin classifier at rate $O(1/\log t)$.
- The sampling scheme may be with replacement or without replacement; the largest learning rate for which the loss converges is proportional to the batch size in the first case.
- If the learning rate is kept proportional to the batch size, the convergence rate in epochs does not depend on the batch size, when the support vectors span the data.

## Limits

The results concern a homogeneous linear predictor. The paper reports an experiment with a convolutional network on CIFAR-10 as motivation, not as a proof for networks.
