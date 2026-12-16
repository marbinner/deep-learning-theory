---
type: paper
title: "Simplicity Bias in 1-Hidden Layer Neural Networks"
authors: [Depen Morwani, Jatin Batra, Prateek Jain, Praneeth Netrapalli]
year: 2023
venue: "NeurIPS 2023"
arxiv: "2302.00457"
summary: "Defines low-dimensional simplicity bias, proves that rich-regime gradient flow on independent features relies only on a linearly separable coordinate, and measures low-dimensional dependence on real datasets."
review: draft
---

## What it shows

- Defines low-dimensional simplicity bias (LD-SB): a model depends approximately only on a low-dimensional projection $P$ of the input, while a model trained on the orthogonal complement $P_\perp x$ can still achieve high accuracy (Definition 1.1).
- Proves that for any independent features model dataset with a bounded density and support, one coordinate separable by a linear boundary with margin $\gamma\ge 1$, other coordinates not linearly separable, and at least one other coordinate that can perfectly classify the label, gradient flow on an infinite-width one-hidden-layer ReLU network under rich initialization and cross-entropy loss converges to a rank-one function of the linearly separable coordinate (Theorem 4.1). See [[Gradient flow on a one-hidden-layer network with independent features relies only on a linearly separable coordinate]].
- Proves an analogous low-dimensional dependence in the lazy/NTK regime for a point-mass independent-features dataset (Theorem 4.2), and empirically measures low-dimensional input dependence of trained networks on Imagenette and Waterbirds-Landbirds (Section 4.4).

## Limits

- The rich-regime theorem assumes that the gradient flow converges and satisfies the technical convergence conditions of its Appendix E, taken from prior work on infinite-width networks; it is an asymptotic statement about infinite width and does not cover finite-width or deeper networks.
- The empirical evidence on real datasets measures low-dimensional dependence through projections and projected retraining rather than a proof about individual semantic features.

> [!notation]
> - $P$ — the rank-one projection onto the coordinate the model depends on.
> - $\gamma$ — the margin of the linearly separable coordinate.
