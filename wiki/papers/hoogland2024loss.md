---
type: paper
title: "Loss Landscape Degeneracy and Stagewise Development in Transformers"
authors: [Jesse Hoogland, George Wang, Matthew Farrugia-Roberts, Liam Carroll, Susan Wei, Daniel Murfet]
year: 2024
venue: arXiv preprint
arxiv: "2402.02364"
summary: Tracks the local learning coefficient, a measure of loss-landscape degeneracy, through the training of two transformers, and finds plateaus in its estimate separating stages that mark interpretable changes in behaviour and structure.
review: draft
---

## What it shows

- Defines the local learning coefficient (LLC) of a local minimum as the volume-scaling rate of the population loss near it, a measure of how degenerate the loss landscape is there, and estimates it at training checkpoints with stochastic-gradient Langevin dynamics (Sections 4 and A.1).
- Defines stage boundaries as plateaus of the estimated LLC curve, motivated by the singular learning process, and identifies them by smoothing the LLC curve and taking local minima of its absolute derivative (Sections 5 and B.1).
- Reports [[Degeneracy plateaus divide transformer training into stages]]: a two-layer attention-only transformer trained on a subset of the Pile develops five stages whose boundaries coincide with interpretable changes — bigram statistics in LM1, frequent $n$-grams and positional information in LM2, previous-token heads and induction heads in LM3 and LM4 — and an in-context linear regression transformer develops five stages with in-context learning acquired in LR2 (Sections 5 and 6).

## Limits

The LLC is defined for a loss that is a negative log likelihood and for local minima of it, and the paper's losses include terms from overlapping context prefixes and are estimated along the training trajectory rather than at a minimum; the paper checks that neither changes the estimates much (Section 4). The connection between the singular learning process and stagewise development is left as an open question, the stage division is one training run per model, and the paper states that it does not claim the reported stages are the only interesting changes or that they are exhaustive.
