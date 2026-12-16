---
type: paper
title: "Reducing Class-Wise Performance Disparity via Margin Regularization"
authors: [Beier Zhu, Kesen Zhao, Jiequan Cui, Qianru Sun, Yuan Zhou, Xun Yang, Hanwang Zhang]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2602.00205"
summary: Derives a class-sensitive margin generalization bound in which per-class feature variability sets the margin, and proposes margin regularization for balanced classwise accuracy.
review: draft
---

## What it shows

- Proposition 1 bounds the zero-one risk of a linear scorer by the empirical classwise margin cross-entropy loss plus a complexity term that sums each class's feature variability divided by its squared class margin (Lemma 2 and Proposition 1).
- Corollary 1 gives the per-class margins minimizing that complexity term under a fixed average margin: each class margin is proportional to its feature variability raised to the one-third power.
- Reports experiments on CIFAR-100 and ImageNet with several backbones in which class-sensitive margins and representation regularization improve hard-class accuracy and reduce classwise disparity.

## Limits

- The main theory and experiments are for class-balanced training data; Appendix Discussion 4 says the main experiments omit class-imbalanced evaluation to disentangle imbalanced class numbers from imbalanced feature spreads, and then evaluates MR2 combined with logit adjustment on class-imbalanced CIFAR-100-IB-100 (Table 7).
- The statistic driving the bound is per-class feature variability, the squared norm of the class feature mean plus the mean squared deviation around it, not a statistic of the classwise margin distribution, and class frequency is not varied in the main analysis.
- The bound concerns a linear scorer in a feature map with bounded weight norm, and the experiments use exponential moving averages of feature statistics rather than a frequency sweep.
