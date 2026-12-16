---
type: assumption
summary: "The target is a real-valued function on a closed and bounded subset of the input space that does not expand distances in the L_q metric."
axis: target
source: "[[anil2019sorting]]"
locator: "Definition 1 and Theorem 3"
review: draft
---

Let $Q \subset \mathbb{R}^d$ be a closed and bounded set, hence compact, equipped with the $\ell_q$ metric for a fixed $q \ge 1$. The target $f^\star: Q \to \mathbb{R}$ is 1-Lipschitz in that metric:

$$\lvert f^\star(x) - f^\star(x') \rvert \le \lVert x - x' \rVert_q \qquad \text{for all } x, x' \in Q.$$

```quote
Given a metric space $(X,d_{X})$ where $d_{X}$ denotes the metric on $X$, we write $C_{L}(X,\mathbb{R})$ to denote the space of all 1-Lipschitz functions mapping $X$ to $\mathbb{R}$ (with respect to the $L_{p}$ metric).
```

> [!notation]
> - $Q$ — the compact subset of the input space on which the target is defined; the source writes it $X$.
> - $q$ — the norm exponent of the $\ell_q$ metric on the domain; the source writes it $p$, which the wiki reserves for the number of parameters.

## Remarks

- The source writes the domain as a closed and bounded subset $X$ of $\mathbb{R}^n$ and the norm exponent as $p$; this note writes $Q \subset \mathbb{R}^d$ and $q$.
- The source defines the space of 1-Lipschitz functions from its domain to the real numbers with respect to the $L_p$ metric; this note states the same condition on one target function.
- The condition restricts the target only; it says nothing about the network, the data or the loss.
