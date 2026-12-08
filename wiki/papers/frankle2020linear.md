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
- Finds that standard vision networks on MNIST, CIFAR-10 and ImageNet become stable to SGD noise early in training, after which the outcome is determined to a linearly connected minimum.
- Finds that extremely sparse subnetworks found by iterative magnitude pruning reach full accuracy only when they are stable to SGD noise.
- Generalizes iterative magnitude pruning to rewind the remaining weights to an early training step rather than to initialization, and finds matching subnetworks for ResNet-50 and Inception-v3 on ImageNet when rewinding to early training.
- Reports that at initialization, standard ResNet-20, VGG-16, ResNet-50 and Inception-v3 do not yield matching subnetworks at nontrivial sparsity.

## Limits

The study is empirical and covers image classification. The rewound subnetworks are no longer randomly initialized, so the authors call them matching rather than winning tickets. The paper does not show that a sparse subnetwork found at initialization trains in isolation in the larger settings.
