---
type: assumption
axis: initialization
summary: "The value matrix is the identity and the query-key product has operator norm at most one."
source: "[[karagodin2025normalization]]"
locator: "Theorem 4.3"
review: draft
---

In the [[Normalized attention dynamics|normalized attention dynamics]], the value matrix is the identity, $V = I_d$, and the query matrix $Q$ and key matrix $C$ (the source writes `K`) satisfy

$$\lVert Q^\top C \rVert \le 1.$$

```quote
Consider the normalized attention dynamics with $V=I_{d}$ and arbitrary $Q,K$ s.t. $\|Q^{\top}K\|\leq 1$, initialized at $\theta_{1}(0),\ldots,\theta_{n}(0)$ in a local cone, namely $\langle\theta_{j}(0),\theta_{k}(0)\rangle\geq 1-\delta$ for $\delta<1/(100n^{2}\beta^{2})$.
```

## Remarks

- The condition restricts the weight parameterization to an identity value matrix and a bounded query-key product; the initial cone condition is [[Tokens initialized in a local cone]].
