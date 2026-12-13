---
type: paper
title: "Loss Landscape Degeneracy and Stagewise Development in Transformers"
authors: [Jesse Hoogland, George Wang, Matthew Farrugia-Roberts, Liam Carroll, Susan Wei, Daniel Murfet]
year: 2025
venue: "Transactions on Machine Learning Research (TMLR), 2025"
arxiv: "2402.02364"
summary: Tracks the local learning coefficient, a measure of loss-landscape degeneracy, through the training of two transformers, and finds plateaus in its estimate separating stages whose boundaries mostly coincide with interpretable changes.
review: draft
---

## What it shows

- Defines the local learning coefficient (LLC) of a local minimum as the volume-scaling rate of the population loss near it, a measure of how degenerate the loss landscape is there, and estimates it at training checkpoints — which are not local minima of the population loss — with stochastic-gradient Langevin dynamics (Sections 4, A.3 and A.7).
- Defines stage boundaries as plateaus of the estimated LLC curve, motivated by the singular learning process, and identifies them by smoothing the LLC curve and taking local minima of its absolute derivative (Sections 5 and B.1).
- Reports [[Degeneracy plateaus divide transformer training into stages]]: a two-layer attention-only transformer trained on a subset of the Pile develops five stages whose boundaries — most of them — coincide with interpretable changes, bigram statistics in LM1, frequent $n$-grams and positional information in LM2, previous-token heads and induction heads in LM3 and LM4, and no significant change in LM5; and an in-context linear regression transformer develops five stages with in-context learning acquired in LR2 (Sections 5, 6 and 7).

## Limits

The LLC is defined for a loss that is a negative log likelihood and for local minima of it, and the paper's losses include terms from overlapping context prefixes and are estimated along the training trajectory at checkpoints that are not local minima; the paper checks that neither changes the estimates much (Sections 4 and A.7). The connection between the singular learning process and stagewise development is left as an open question, the stage division is one training run per model, and the paper states that the stage divisions and interpretations are specific to the training runs it reports and that it does not claim the reported stages are the only interesting changes or that they are exhaustive.
