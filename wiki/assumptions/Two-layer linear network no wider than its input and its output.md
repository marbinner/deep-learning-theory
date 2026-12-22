---
type: assumption
summary: The hidden layer of a two-layer linear network has at most as many units as the input has entries and at most as many as the output has.
axis: [architecture, regime]
source: "[[marcotte2026intrinsic]]"
locator: "Theorem 3.8"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
implies: ["[[Two-layer linear network no wider than the larger of its input and its output]]"]
review: draft
---

A [[deep linear network (definition)|linear network]] with $L = 2$ has a width $m \le \min(c, d)$, where $c$ is the output and $d$ the input dimension.

```quote
Consider $\theta_{0}\coloneqq(U_{t=0},V_{t=0})$ where both $U_{t=0}\in\mathbb{R}^{n\times r}$ and $V_{t=0}\in\mathbb{R}^{m\times r}$ have full rank $r\leq\text{min}(n,m)$, and assume $S=\lambda\mathrm{Id}_{r}$ for some $\lambda\in\mathbb{R}$. Then, on a neighborhood $\Omega$ of $\theta_{t=0}$:
```

## Remarks

- The end-to-end matrix then has rank at most $m$. A matrix of full rank can be reached only if $m = \min(c,d)$.
