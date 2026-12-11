---
type: paper
title: "Batch Renormalization: Towards Reducing Minibatch Dependence in Batch-Normalized Models"
authors:
  - Sergey Ioffe
year: 2017
venue: "Advances in Neural Information Processing Systems 30 (NIPS 2017)"
arxiv: "1702.03275"
summary: Proposes batch renormalization, batch normalization with an affine correction of the standardized activations towards population estimates, held constant in the gradient, improving training with small or non-i.i.d. minibatches.
review: draft
---

## What it shows

- It defines batch renormalization ([[Batch renormalization]]) as batch normalization followed by a per-dimension affine correction, clipped and treated as constant for the gradient, that corrects the standardized activation towards the population estimates of its mean and standard deviation (Section 3, Algorithm 1). At inference the layer is the batch normalization with those population estimates.
- The correction is the identity in expectation when the population estimates are the expectations of the batch statistics, and batch normalization is the special case of no correction (Section 3).
- In practice the bounds start tight, at no correction at all, which is batch normalization, and are relaxed during training (Section 3, Section 4).
- On Inception-v3 with ImageNet, replacing batch normalization with batch renormalization keeps the accuracy with minibatches of 32 (78.5% vs 78.3% top-1 validation after 130k steps) and improves it markedly with minibatches of 4 (76.5% vs 74.2%) or with non-i.i.d. minibatches of 2 images per label (78.5% vs 67%) (Section 4, Figures 1–3).

## Limits

The paper gives no theorem. The interpretation of the correction as a null-space projection of the gradient (Section 3) is an algebraic observation about the backpropagation formulas, and the improvement on small and non-i.i.d. minibatches is measured on one architecture, Inception-v3 on ImageNet, with one hyperparameter setting for the correction schedules.
