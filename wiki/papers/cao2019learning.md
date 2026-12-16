---
type: paper
title: "Learning Imbalanced Datasets with Label-Distribution-Aware Margin Loss"
authors: [Kaidi Cao, Colin Wei, Adrien Gaidon, Nikos Arechiga, Tengyu Ma]
year: 2019
venue: "Advances in Neural Information Processing Systems 32 (NeurIPS 2019)"
arxiv: "1906.07413"
summary: Derives a per-class margin generalization bound for imbalanced classification and uses it to set class-dependent margins inversely proportional to the fourth root of class sample counts.
review: draft
---

## What it shows

- Theorem 2 bounds the balanced-class test error by the average over classes of the empirical class-margin error, a Rademacher complexity term divided by the class margin, and a term of order one over the square root of the class sample count.
- Theorem 3 shows that for binary classification with a total margin budget, shifting the bias to give the two classes margins proportional to the inverse fourth root of their sample counts attains the best bound of Theorem 2.
- Defines label-distribution-aware margin loss with per-class margins of the form proportional to $n_j^{-1/4}$ and reports experiments on imbalanced CIFAR, Tiny ImageNet and iNaturalist 2018.

## Limits

- The optimal margin formula of Theorem 3 is for two classes with a separable training set and a hypothesis class of neural networks with a bias term; the multi-class loss uses a normalized version of the two-class formula.
- The bound is in terms of a chosen per-class margin threshold and the empirical fraction of class examples whose margin is below it, not a full classwise margin distribution, and it does not test which distributional statistic predicts the error of the rarest classes when class frequencies are varied.
- The experiments report overall and class-group metrics rather than fitting a statistic of per-class margin distributions to classwise test error.
