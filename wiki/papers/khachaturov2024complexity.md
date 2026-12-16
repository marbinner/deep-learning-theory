---
type: paper
title: "Complexity Matters: Effective Dimensionality as a Measure for Adversarial Robustness"
authors: [David Khachaturov, Robert Mullins]
year: 2024
venue: "arXiv preprint arXiv:2410.18556"
arxiv: "2410.18556"
summary: Measures the effective dimensionality of the Hessian of many commercial classification models and reports a near-linear inverse relationship between that dimensionality and their adversarial robustness on CIFAR-10, CIFAR-100 and ImageNet.
review: draft
---

## What it shows

- Across ResNet, ShuffleNetV2 and YOLOv8 models on ImageNet, and ResNet, MobileNetV2, RepVGG, ShuffleNetV2 and VGG models on CIFAR-10 and CIFAR-100, models with lower effective dimensionality of the Hessian of the loss generally show higher relative accuracy under PGD, AutoAttack and Gaussian-noise attacks (Section 4.3).
- The effective dimensionality of the models decays as the number of trainable parameters grows, with outliers: ResNet on ImageNet and VGG on CIFAR (Section 4.1).
- Adversarial training and its variants reduce the effective dimensionality: on ResNet18, Adversarial Weight Perturbation lowered it by 24.0 per cent and AWP with extra data by 29.3 per cent on average relative to the standard-training baseline, and the reduction tracks the gain in relative adversarial performance, with the lowest reported $R^2$ of 0.73 (Section 4.4).
- Between model classes, the correlation between parameter count and robustness is small, which the authors read as a reason to prefer the effective dimensionality as a complexity measure (Sections 2.3 and 4.2).

## Limits

- The paper states that its findings are purely empirical and "do not establish a direct causal relationship between effective dimensionality and adversarial robustness" (Section 5.1).
- There are outliers in both the dimensionality-versus-size and the dimensionality-versus-robustness plots: ResNet on ImageNet and VGG on CIFAR (Sections 4.1 and 4.3).
- The models tested are limited by resource constraints; whether the trend holds for larger models is unclear (Section 5.1).
- The robustness metric is relative accuracy under attack at chosen perturbation budgets, white-box, for the $\ell_\infty$ norm under PGD and AutoAttack and Gaussian noise under the stated budgets (Section 3).