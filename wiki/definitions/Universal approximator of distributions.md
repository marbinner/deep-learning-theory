---
type: definition
kind: property
title: "Universal approximator of distributions"
summary: A property of a set of distributions on a finite set, that its closure is the whole simplex, so that every distribution can be approximated arbitrarily well by one in the set.
source: "[[montufar2018restricted]]"
locator: "Section 6"
review: draft
---

Let $\mathcal{X}$ be a finite set and $\mathcal{M}$ a set of probability distributions on $\mathcal{X}$. The set $\mathcal{M}$ is a **universal approximator of distributions on $\mathcal{X}$** if for every distribution $q$ on $\mathcal{X}$ and every $\delta>0$ there is a distribution in $\mathcal{M}$ whose total variation distance from $q$ is below $\delta$. Equivalently, the closure of $\mathcal{M}$ in the simplex of distributions on $\mathcal{X}$ is that whole simplex.

```quote
The universal approximation question asks for the smallest model within a class of models, which is able to approximate any given probability distribution on its domain to within any desired degree of accuracy.
```

> [!notation]
> - $\mathcal{M}$ — a model: a set of probability distributions on a finite set.
> - $\delta$ — how close the approximation has to be.
> - $q$ — a probability distribution on the visible states.

## Remarks

- The property is about what a model can represent with the best choice of its parameters. It says nothing about whether training finds those parameters.
- The source states its approximation results as "can approximate ... arbitrarily well" without naming a distance; the definition above uses the total variation distance, the weakest of the usual choices: a model that is a universal approximator in the Kullback-Leibler divergence or in the $L_1$ distance is one in total variation, since both of those dominate it.