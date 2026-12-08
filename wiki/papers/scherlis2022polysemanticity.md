---
type: paper
title: "Polysemanticity and Capacity in Neural Networks"
authors: [Adam Scherlis, Kshitij Sachan, Adam S. Jermyn, Joe Benton, Buck Shlegeris]
year: 2022
venue: arXiv preprint
arxiv: "2210.01892"
summary: Defines the capacity a feature consumes in an embedding space, derives the capacity allocation that minimizes a quadratic toy model's loss, and classifies the geometry of embedding matrices that use all available capacity.
review: draft
---

## What it shows

- Defines the capacity of a feature as the fraction of a dimension its embedding vector occupies, and bounds the total capacity of an embedding by its dimension.
- Derives the optimal capacity allocation for a two-layer model with quadratic activations, as a function of each feature's importance, the input kurtosis and a Lagrange multiplier fixed by the total capacity.
- Shows that the optimal allocation ignores unimportant features, represents important features with a full dimension, and represents features polysemantically only where their marginal loss reductions are equal.
- Characterizes every efficient embedding matrix, one that uses all available capacity, as block-semi-orthogonal: a rotation and a permutation of a block-diagonal matrix whose blocks are scalar multiples of matrices with orthonormal rows.

## Limits

The analysis concerns a model with quadratic activations, a single learned linear layer and synthetic independent features. The geometry is a static characterization of efficient embedding matrices, not a result about how training reaches them. The authors say that which definition of capacity is more useful in realistic models remains to be seen.
