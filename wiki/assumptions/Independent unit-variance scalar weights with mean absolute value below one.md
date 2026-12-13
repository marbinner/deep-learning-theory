---
type: assumption
summary: The scalar weights start independent and identically distributed with mean zero and variance one, with a bounded chance of being near zero and a mean absolute value below one by a constant, as Gaussian and uniform weights are.
axis: initialization
source: "[[shamir2019exponential]]"
locator: "Assumption 2 and Lemma 1"
review: draft
---

The weights $w_1, \ldots, w_L$ of a [[Deep linear network of width one|network of width one]] start independent, each with mean zero and variance one: the Xavier initialization of a network of width one. Two constants that do not depend on the depth bound the law of one weight. The chance that it lies within any distance of zero is at most a constant times that distance, and its mean absolute value is at most one minus a constant.

```quote
$w_{1}(1),\ldots,w_{k}(1)$ are drawn i.i.d. from a zero-mean, unit variance distribution such that [...] where $c_{1},c_{2}>0$ are absolute constants independent of $k$.
```

## Remarks

- The source's Lemma 1 shows that standard Gaussian weights meet the second condition with a mean absolute value below $0.8$, and uniform weights of variance one with one below $0.9$. Any law of mean zero and variance one other than the uniform law on $\{-1, +1\}$ has a mean absolute value below one. The first condition holds for any law with a bounded density.
