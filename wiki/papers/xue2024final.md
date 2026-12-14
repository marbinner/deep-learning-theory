---
type: paper
title: "Investigating the Impact of Model Width and Density on Generalization in Presence of Label Noise"
authors: [Yihao Xue, Kyle Whitecross, Baharan Mirzasoleiman]
year: 2024
venue: "Proceedings of the Fortieth Conference on Uncertainty in Artificial Intelligence (UAI 2024), PMLR 244:3912-3935"
arxiv: "2208.08003"
summary: Under a sufficiently large noise-to-sample-size ratio, label noise turns the test loss in the model width into a final ascent, so optimal generalization is at intermediate widths.
review: draft
---

## What it shows

- The *final ascent*: under a sufficiently large noise-to-sample-size ratio, test loss in the model width falls, rises and falls again and then rises a last time, so that optimal generalization is achieved at intermediate widths (Section 3.1, Theorem 3.1).
- That the final ascent is a variance effect: the noise-dependent part of the variance of the test loss grows with the width and its scale is set by the noise-to-sample-size ratio, which turns the unimodal variance of the clean part into an increasing-decreasing-increasing shape (Theorem 3.1, Section 3.1).
- That stronger $\ell_2$ regularization and robust learning methods against label noise exacerbate the final ascent, and that increasing the sample size alleviates it (Section 4).
- That model density is a further dimension: optimal generalization occurs at intermediate density, and wider but sparser models generalize better under label noise (Section 3.2).
- Empirically on two-layer ReLU networks on [[MNIST]], ResNets and ViTs on [[CIFAR-10]] and [[CIFAR-100]], and an InceptionResNet-v2 on Stanford Cars with real-world noisy labels (Section 4).

## Limits

- The theory is for a two-layer linear network with a random first layer trained by ridge regression, in a high-dimensional limit with the sample size much larger than the input dimension (Section 3.1); the networks are studied empirically.
- The paper does not test the [[Effective model complexity]] account of [[double descent]]; it studies how label noise changes the shape of the test loss curve as the model width grows.
