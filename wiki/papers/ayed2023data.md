---
type: paper
title: "Data pruning and neural scaling laws: fundamental limitations of score-based algorithms"
authors: [Fadhel Ayed, Soufiane Hayou]
year: 2023
venue: "Transactions on Machine Learning Research (reviewed on OpenReview, https://openreview.net/forum?id=iRTL4pDavo)"
arxiv: "2302.06960"
summary: Proves that score-based data pruning algorithms are not consistent for rich model classes, and not valid for small compression levels; observes that they underperform random pruning at high compression on CIFAR-10 and CIFAR-100.
review: draft
---

## What it shows

- A data pruning algorithm is a map that takes a finite dataset and a compression level `r` to a subset of `r n` examples. It is **consistent** at `r` if the pruned empirical loss converges to the full-data risk, and **valid** if the performance gap of the model trained on the subset vanishes as the number of examples grows.
- A score-based pruning algorithm keeps the examples with the smallest values of a score function. Asymptotically it acts as a rejection rule: the retained data converge to the restriction of the data distribution to an acceptance region, rescaled to a probability measure.
- **Theorem 1.** For binary classification, any score-based pruning algorithm with an adapted score function, for a model class with the universal approximation property and a loss that is non-negative and vanishes only at the true label, is not consistent for some hyper-parameters.
- **Theorem 2.** If the score function depends on the labels, then for some hyper-parameters and some compression level `r_0` the algorithm is not valid for any `r` below `r_0`: the error of the pruned training does not converge to the best error of the model class, even with unlimited data.
- **Theorem 3.** For any score-based pruning algorithm there is a data distribution for which it is not valid below some compression level, so no such algorithm is valid for every distribution.
- The paper proposes a calibration protocol that reserves a fraction of the budget for uniformly random examples, proves it consistent, and observes it to recover the performance of random pruning at high compression.
- On CIFAR-10 with ResNet-18 and CIFAR-100 with ResNet-34, GraNd and an uncertainty score fall below random pruning once the compression level is below about 0.3; DeepFool is generally the best of the three and is close to random pruning when the subset is selected at epoch 1.

## Limits

- Theorems 1 and 2 are asymptotic in the number of examples with the model class fixed, and use the universal approximation property; the paper says the limitations could require unrealistically large models, and supports them with the CIFAR experiments.
- The framework does not cover the proportional regime in which the number of parameters grows with the number of examples.
- The calibration protocol is proved consistent, but the paper says it does not systematically beat random pruning, and that whether calibrated pruning can beat the power law remains open.
- The pruning scores must be adapted, that is continuous with level sets of measure zero; this is a technical condition that the paper says is generally satisfied.
