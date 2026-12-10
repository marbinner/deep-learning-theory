---
type: paper
title: "Simple and Scalable Predictive Uncertainty Estimation using Deep Ensembles"
authors: [Balaji Lakshminarayanan, Alexander Pritzel, Charles Blundell]
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1612.01474"
summary: Proposes deep ensembles, independently trained networks whose predictions are averaged, as a simple method for calibrated uncertainty and out-of-distribution detection.
review: draft
---

## What it shows

- A recipe: train a number of networks independently from different random initializations, each with a proper scoring rule, and combine their predictive distributions as a uniformly weighted mixture (Sections 2.2 to 2.4, Algorithm 1).
- Increasing the number of networks improves classification accuracy, negative log likelihood and Brier score on MNIST with a three-hidden-layer multilayer perceptron and on SVHN with a VGG-style convolutional network, and the improvement is significant over Monte Carlo dropout at the same number of samples (Section 3.4, Figure 2).
- On ImageNet with an Inception network, increasing the ensemble size lowers top-1 and top-5 error and improves negative log likelihood and Brier score (Section 3.4, Table 5).
- On MNIST against NotMNIST the predictive entropy of deep ensembles on the unseen classes grows much faster with ensemble size than that of Monte Carlo dropout; on SVHN against CIFAR-10 the paper reports that the ensemble gives higher uncertainty on the unseen classes while MC-dropout is overconfident, so the ensembles are less overconfident on out-of-distribution inputs (Section 3.5, Figure 3).
- On regression benchmarks the ensemble's negative log likelihood is better than or competitive with probabilistic backpropagation and Monte Carlo dropout, while its root mean squared error is sometimes slightly worse (Section 3.3, Table 1).
- Training each network by maximum likelihood with a proper scoring rule and averaging the predictive distributions gives well-calibrated uncertainty; training with mean squared error and using the empirical variance of the members' predictions is worse on the toy regression problem (Section 3.2, Figure 1).

## Limits

The paper reports experiments, not a bound: it does not prove that a deep ensemble is calibrated or that it detects out-of-distribution inputs, and its comparisons are on its own benchmarks and architectures. The ensembles need one independent training run per member, so the cost grows linearly with the number of members. Adversarial training is part of the recipe but the paper reports that its benefit is small or absent for ensembles of more than one network on SVHN (Section 3.4).