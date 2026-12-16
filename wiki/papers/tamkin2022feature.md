---
type: paper
title: "Feature Dropout: Revisiting the Role of Augmentations in Contrastive Learning"
authors: ["Alex Tamkin", "Margalit Glasgow", "Xiluo He", "Noah Goodman"]
year: 2022
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2212.08378"
summary: "Shows empirically and in a linear model that label-destroying augmentations can help contrastive learning in multi-task settings by preventing one feature from suppressing the learning of others."
review: draft
---

## What it shows

- Observes that common augmentations can change the label for some downstream tasks, and formalizes augmentation collisions: if an augmentation can map two inputs to the same point and a representation is invariant to it, the representation cannot distinguish them (Section 2, Appendix B).
- Trains SimCLR with Viewmaker augmentations on image datasets with two superimposed tasks (CIFAR-10 object class plus an overlaid shape, digit or letter) and an audio dataset with speech and background sound; the viewmaker augmentations stochastically destroy the overlaid feature, yet linear probes retain good accuracy on both tasks and often outperform expert augmentations (Section 3, Tables 1–2).
- Analyzes a linear contrastive model with several ground-truth features whose correlations across augmentation pairs are controlled by coefficients $\alpha_k$; Theorem 4.1 shows that adding noise to one learned feature can make the next gradient step learn other features faster (Section 4).
- Argues that in a foundation-model setting with multiple downstream tasks, label-destroying augmentations can serve as feature dropout rather than merely discarding task information (Sections 4–6).

## Limits

- The empirical analysis is limited to four synthetic datasets spanning vision and audio, with two downstream tasks each; the theoretical analysis is a linear model trained with gradient descent.
- The argument concerns multiple tasks and feature competition, not a single fixed downstream task; the paper notes that destructive perturbations must leave the label information accessible often enough for the encoder to retain it.
- The viewmaker augmentations are bounded perturbation networks trained adversarially, not standard hand-designed augmentations or an arbitrary class-changing augmentation distribution.

> [!notation]
> - $\alpha_k$ — the correlation across an augmentation pair of the $k$-th ground-truth feature.
