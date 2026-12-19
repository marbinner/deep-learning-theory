---
type: paper
title: "Linear Mode Connectivity and the Lottery Ticket Hypothesis"
authors: [Jonathan Frankle, Gintare Karolina Dziugaite, Daniel M. Roy, Michael Carbin]
year: 2020
venue: Proceedings of the 37th International Conference on Machine Learning, PMLR 119:3259–3269
arxiv: "1912.05671"
summary: Shows that iterative magnitude pruning finds matching subnetworks only when they are stable to SGD noise, and that rewinding to early training extends the lottery ticket observations to ImageNet-scale networks.
review: draft
---

## What it shows

- Introduces instability analysis: train two copies of a network from the same weights with different SGD noise and measure the error barrier along the linear path between the resulting networks.
- Finds that the standard vision networks of its experiments become stable to SGD noise early in training — after 3% of training for ResNet-20 on CIFAR-10, and after 20% and 16% of training for ResNet-50 and Inception-v3 on ImageNet, on the test set, where train-set stability of ResNet-50 occurs later and does not occur for Inception-v3 within the range analysed — after which the outcome of optimization is determined to a linearly connected minimum; only LeNet is stable at initialization.
- Finds that extremely sparse subnetworks found by iterative magnitude pruning are matching — an accuracy drop below 0.2%, the source's margin for noise — only when they are stable to SGD noise.
- Generalizes iterative magnitude pruning to rewind the remaining weights to an early training step rather than to initialization, and finds matching subnetworks for ResNet-50 and Inception-v3 on ImageNet when rewinding to early training.
- Reports that at initialization, standard ResNet-20, VGG-16, ResNet-50 and Inception-v3 do not yield matching subnetworks at nontrivial sparsity.

## Limits

The study is empirical and covers image classification. The rewound subnetworks are no longer randomly initialized, so the authors call them matching rather than winning tickets.
