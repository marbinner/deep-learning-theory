---
type: definition
kind: object
summary: The vector that assigns to each input feature its contribution to a model's prediction, relative to a baseline input.
source: "[[sundararajan2017axiomatic]]"
locator: "Definition 1"
review: draft
---

Let $f:\mathbb{R}^d\to[0,1]$ be the function a network computes, $x$ an input and $x'$ a baseline input. An **attribution** of the prediction at $x$ relative to $x'$ is a vector $A(x,x')\in\mathbb{R}^d$ whose entry $a_i$ is the contribution of the $i$-th input feature to $f(x)$.

```quote
Formally, suppose we have a function $F:\mathsf{R}^{n}\rightarrow[0,1]$ that represents a deep network, and an input $x=(x_{1},\ldots,x_{n})\in\mathsf{R}^{n}$. An attribution of the prediction at input $x$ relative to a baseline input $x^{\prime}$ is a vector $A_{F}(x,x^{\prime})=(a_{1},\ldots,a_{n})\in\mathsf{R}^{n}$ where $a_{i}$ is the contribution of $x_{i}$ to the prediction $F(x)$.
```

> [!notation]
> - $A(x,x')$ — the attribution vector of the prediction at the input relative to the baseline.
> - $a_i$ — the attribution of input feature $i$: its entry in $A(x,x')$.

## Remarks

- The definition does not say how the entries are computed, so it covers every attribution method, and it makes the baseline part of the object: the same method with two baselines gives two attributions.
- The source writes the input dimension as `n` and the function as `F`; this note writes $d$ and $f$, the wiki's symbols for the input dimension and the function a network computes. The source's output range $[0,1]$ is a normalization of the score and plays no part in the statements that use this definition.
