---
type: paper
title: "ELM: Embedding and Logit Margins for Long-Tail Learning"
authors: [Wittawat Jitkrittum, Aditya Krishna Menon, Ankit Singh Rawat, Sanjiv Kumar]
year: 2022
venue: "arXiv preprint"
arxiv: "2204.13208"
summary: Combines logit margins with a per-class embedding pull regularizer for long-tail learning, bounds generalization through class-conditional embedding spread, and plots classwise margin CDFs.
review: draft
---

## What it shows

- Defines the per-example logit margin as the gap between the true-class logit and the largest other logit, and plots the cumulative distribution of these margins for instances of individual classes on CIFAR100-LT (Appendix B.1, Figure 6).
- Proposes ELM, which adds an embedding pull term with a class-specific slack to a logit-adjusted cross-entropy loss, and reports that it shifts tail-class margin distributions and reduces their variance.
- Proposition 2 gives a binary generalization bound for logit-adjusted cross-entropy in terms of the per-class sample sizes and average pull regularizer, which is related to class-conditional embedding variance (Proposition 1).

## Limits

- The margin-distribution plots are empirical illustrations on CIFAR100-LT; the paper does not define or test a statistic of these distributions as a predictor of rarest-class error across changes in class frequency.
- Proposition 2 is binary and its bound is on the joint-distribution error; the paper notes consistency for balanced error when the logit adjustment is set from the label prior.
- The embedding variance bound of Proposition 1 is for a Gaussian-style pull objective and does not cover arbitrary architectures or optimizers.
