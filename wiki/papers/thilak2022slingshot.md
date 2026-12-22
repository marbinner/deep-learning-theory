---
type: paper
title: "The Slingshot Mechanism: An Empirical Study of Adaptive Optimizers and the Grokking Phenomenon"
authors: [Vimal Thilak, Etai Littwin, Shuangfei Zhai, Omid Saremi, Roni Paiss, Joshua Susskind]
year: 2022
venue: arXiv preprint
arxiv: "2206.04817"
summary: Reports cyclic phases of weight-norm growth and plateau in adaptive optimizers late in training, and finds that grokking without explicit regularization occurs at their onset.
review: draft
---

## What it shows

- Trains transformers, MLPs, deep linear networks and a VGG-like convolutional network with Adam, AdamW and RMSProp on algorithmic datasets, CIFAR-10 and synthetic data.
- Observes a repeating cycle in the terminal phase of training: the last-layer weight norm grows, the training loss spikes and the norm plateaus, while the features change mainly at the transition.
- Reports [[Grokking at the onset of slingshots]]: without explicit regularization, grokking occurs at the onset of these cycles, and is absent when the cycles are suppressed by a larger adaptive-optimizer constant or when the optimizer is SGD.
- Finds that weight decay, or normalizing the features and the classifier weights, gives comparable generalization without the instability.

## Limits

The mechanism is observed empirically and the paper offers only a heuristic account of why it happens. It does not give a theoretical derivation of the cycles, and its claim that grokking almost always coincides with them is stated for the settings it tried.
