---
type: definition
kind: quantity
title: "Dimension of a probability model"
summary: The number of degrees of freedom of a set of probability distributions, the largest dimension of a piece that is a smooth image of an open subset of a Euclidean space.
source: "[[montufar2018restricted]]"
locator: "Section 5"
review: draft
---

Let $\mathcal{M}$ be a set of probability distributions on a finite set $\mathcal{X}$. Its **dimension** is its dimension as a real algebraic variety: the largest $s$ for which some point of $\mathcal{M}$ has a neighbourhood in $\mathcal{M}$ that is the image of an open subset of $\mathbb{R}^s$ under a one-to-one smooth map whose derivative is injective there.

A model given by a smooth parametrization is of this kind, and its dimension is the maximum rank of the Jacobian of the parametrization over the parameters, as the source states.

```quote
From a geometric standpoint, a basic question we are interested in, is the dimension of the set of distributions that can be represented by our probability model. [...] The dimension of a smoothly parametrized model can be computed as the maximum rank of the Jacobian of the parametrization.
```

> [!notation]
> - $\mathcal{M}$ — a model: a set of probability distributions on a finite set.
> - $s$ — the dimension of the model: the number of its degrees of freedom.

## Remarks

- Under mild conditions, if the dimension equals the number of parameters of a model, the Fisher information matrix of the model is regular almost everywhere and the model is generically locally identifiable ([[montufar2018restricted]], Section 5). A model whose dimension is smaller than its number of parameters is singular in the sense of [[Strictly singular model (definition)]].
- The dimension is computed in the simplex of distributions on $\mathcal{X}$, which has dimension $2^{|\mathcal{X}|}-1$; a model that fills the simplex therefore has that dimension.