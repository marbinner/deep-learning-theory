---
type: definition
kind: quantity
title: "Worst-case divergence to a model"
summary: The largest Kullback–Leibler divergence from a distribution to its closest point in a model, taken over all distributions on the outcome space.
source: "[[montufar2018restricted]]"
locator: "Section 7"
review: draft
---

Let $\mathcal{X}$ be a finite set and $\mathcal{M}$ a set of probability distributions on $\mathcal{X}$. The **worst-case divergence to $\mathcal{M}$** is

$$D_{\mathcal{M}} = \max_{q} \inf_{r \in \mathcal{M}} \operatorname{KL}(q \,\lVert\, r),$$

where $q$ runs over all distributions on $\mathcal{X}$ and $\operatorname{KL}$ is the Kullback–Leibler divergence. It is the best uniform bound on how far the model is from an arbitrary distribution: for every distribution $q$, the infimum of the divergence from $q$ to the model is at most $D_{\mathcal{M}}$, and no smaller number has this property.

```quote
The best possible uniform upper bound on the divergence to a model $\mathcal{M}$ is $D_{\mathcal{M}}=\max_{p}D(p\|\mathcal{M})=\max_{p}\inf_{q\in\mathcal{M}}D(p\|q)$. [...] Maximizing the divergence to a model, over the set of all possible targets, is an interesting problem in its own right.
```

> [!notation]
> - $\mathcal{M}$ — a model: a set of probability distributions on a finite set.
> - $q$ — a probability distribution on the visible states.
> - $r$ — a distribution in the model, the one closest to the target. The source writes `q`.
> - $D_{\mathcal{M}}$ — the worst-case divergence to the model $\mathcal{M}$.

## Remarks

- The source writes the divergence as `D` and its argument as `D(p\|\mathcal{M})`; this note writes the functional as $\operatorname{KL}$, the wiki's symbol for the Kullback–Leibler divergence, and $D_{\mathcal{M}}$ for its maximum.
- The source proves that the divergence to a partition model, whose blocks are disjoint subsets of the outcome space, is at most the logarithm of the size of its largest block, and this bound is tight (Section 7).