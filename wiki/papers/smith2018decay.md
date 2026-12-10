---
type: paper
title: "Don't Decay the Learning Rate, Increase the Batch Size"
authors:
  - Samuel L. Smith
  - Pieter-Jan Kindermans
  - Chris Ying
  - Quoc V. Le
year: 2018
venue: "International Conference on Learning Representations (ICLR) 2018"
arxiv: "1711.00489"
summary: Shows that increasing the batch size during training reproduces the learning curves of a decaying learning rate with fewer parameter updates, because what matters is the noise scale, the scale of the random fluctuations of the SGD dynamics.
review: draft
---

> [!notation]
> - $g$ — the noise scale of the SGD trajectory: the scale of the random fluctuations it makes; the source proves it in Section 2 (after its Equation 3).
> - $\varepsilon$ — the learning rate; the source writes it `$\epsilon$`.
> - $N$ — the size of the training set; the wiki writes the number of training examples `$n$`.

## What it shows

The noise scale of the SGD trajectory is $g=\varepsilon(N/B-1)$ with $\varepsilon$ the learning rate, $N$ the training set size and $B$ the batch size, which for $B\ll N$ the paper approximates as $g\approx\varepsilon N/B$; it controls the magnitude of the random fluctuations of training, decaying the learning rate lowers it, and so does increasing the batch size at constant learning rate (Section 2). On CIFAR-10, schedules that increase the batch size in steps reproduce the training and test curves of the decaying-learning-rate schedules they replace, and on ImageNet they reproduce the test curve, at the same number of epochs but with fewer parameter updates (Section 5, Figures 2, 3 and 6); the paper reads the decay schedules as annealing the noise scale, which is what lets the large-batch runs match the small-batch ones (Section 3).

## Limits

The claim is empirical: the equivalence is measured on image tasks — CIFAR-10 and ImageNet — with SGD, momentum, Nesterov momentum and Adam, and the batch-size schedules are step functions tied to the decay schedules they replace. Increasing the momentum coefficient while scaling the batch size slightly reduced test accuracy (Section 5.2), and the paper does not say how far the batch size can be stretched before test accuracy falls.
