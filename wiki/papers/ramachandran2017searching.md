---
type: paper
title: "Searching for Activation Functions"
authors: [Prajit Ramachandran, Barret Zoph, Quoc V. Le]
year: 2017
venue: arXiv preprint
arxiv: "1710.05941"
summary: Searches for scalar activation functions and finds Swish, the input multiplied by the sigmoid of a scaled input, which for a scale of one is the sigmoid-weighted linear unit.
review: draft
---

## What it shows

- Searches over compositions of unary and binary scalar functions with a ResNet-20 child network on CIFAR-10, using exhaustive search for small spaces and a reinforcement-learning controller for large ones (Sections 2 and 3).
- Defines Swish as the input multiplied by the sigmoid of a scaled input, where the scale is a constant or a trainable parameter for each channel, and reports that it matches or outperforms the rectifier on the models and tasks it tries (Sections 4 and 5).
- States that for a scale of one Swish is equivalent to the Sigmoid-weighted Linear Unit of [[elfwing2017sigmoid]], proposed for reinforcement learning, and that as the scale grows without bound it becomes like the rectifier (Section 4).
- States that Swish is unbounded above and bounded below, and that unlike the rectifier it is smooth and non-monotonic (Section 4).
- Reports ImageNet top-1 accuracy gains of 0.9% for Mobile NASNet-A and 0.6% for Inception-ResNet-v2 when the rectifier is replaced by Swish in the abstract, and gains or ties on CIFAR-10 and CIFAR-100; on English-to-German translation Table 11 has Swish above the rectifier on newstest2013 and newstest2015 and below it on newstest2014 and newstest2016, although the prose beside the table says that Swish outperforms or matches the other baselines (Sections 5.2 to 5.4).

## Limits

The paper evaluates the activation empirically on image classification and machine translation; it gives no theoretical analysis of approximation or optimization. The search was run with one child architecture, ResNet-20 on CIFAR-10, and the authors note that this constrained setting could skew which functions are found. The scale is a free parameter: the statements about the shape hold at a scale of one, and the paper leaves open how much a trained scale helps, reporting only that it improves some models.