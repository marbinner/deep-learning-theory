---
type: assumption
summary: As the dimension grows, the empirical distribution of the pairs of an initial weight and the matching target entry converges weakly, with bounded fourth moments.
axis: [initialization, target]
source: "[[wang2017scaling]]"
locator: "Theorem 1"
models: ["[[Linear regression]]"]
review: draft
---

Let $w_0 \in \mathbb{R}^d$ be the initial weights and $w^\star \in \mathbb{R}^d$ the target weights. As $d \to \infty$ the empirical measure of the $d$ pairs $(w_{0,i}, w^\star_i)$ converges weakly to a probability measure on the plane, and $\frac1d \sum_{i=1}^{d} ( w_{0,i}^4 + w_i^{\star 4} )$ stays bounded.

```quote
Suppose that $\mu_{0}^{n}(x,\xi)$, the empirical measure for the initial vector $\boldsymbol{x}_{0}$ and the target vector $\boldsymbol{\xi}$, converges (weakly) to a deterministic measure $\mu_{0}\in\mathcal{M}(\mathbb{R}^{2})$ as $n\to\infty$.
```

> [!notation]
> - $w^\star$ — the weight vector that generates the labels.

## Remarks

- Entries of $w_0$ and $w^\star$ that are drawn independently from fixed laws with a finite fourth moment meet it with probability one. A target with a fixed number of non-zero entries of order $\sqrt d$ does not have bounded fourth moments.
