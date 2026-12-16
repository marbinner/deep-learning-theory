---
type: paper
title: "Balancing the Scales: A Theoretical and Algorithmic Framework for Learning from Imbalanced Data"
authors: [Corinna Cortes, Anqi Mao, Mehryar Mohri, Yutao Zhong]
year: 2025
venue: "International Conference on Machine Learning (ICML) 2025"
arxiv: "2502.10381"
summary: Introduces class-imbalanced confidence-margin losses, proves consistency and generalization bounds through class-sensitive Rademacher complexity, and derives margin maximization algorithms.
review: draft
---

## What it shows

- Defines binary and multi-class class-imbalanced confidence-margin losses, proves consistency (Theorems 3.3 and 5.3), and derives margin-based generalization bounds in terms of class-sensitive Rademacher complexity (Theorems 3.5 and E.3).
- The multi-class margin bound contains a complexity term proportional to the square root of the sum over classes of the class sample count divided by the squared class confidence margin (Section 5).
- Derives imbalanced margin maximization (IMMAX), which optimizes the margin loss with class-specific confidence margins and a regularizer, and reports experiments on imbalanced classification benchmarks.

## Limits

- The margin parameters are chosen by cross-validation in the algorithm; the paper's explicit guarantee treats the class-sensitive Rademacher complexity bound as an assumption for the hypothesis set and does not derive a single closed-form optimal margin for every multi-class setting.
- The theory is stated for confidence margins of a scorer, not for the full empirical distribution of margins within each class, and it does not compare candidate statistics of those distributions across changes in class frequency.
- The experiments do not identify a distributional statistic of classwise margins that predicts the error on the rarest classes when frequencies change.
