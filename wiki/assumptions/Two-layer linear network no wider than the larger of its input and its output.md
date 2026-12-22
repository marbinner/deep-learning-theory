---
type: assumption
summary: The hidden layer of a two-layer linear network has at most as many units as the larger of the input and the output dimension.
axis: [architecture, regime]
source: "[[marcotte2026intrinsic]]"
locator: "Theorem 3.9"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

A [[deep linear network (definition)|linear network]] with $L = 2$ has a width $m \le \max(c, d)$, where $c$ is the output and $d$ the input dimension.

```quote
Assume that both $U_{t=0}\in\mathbb{R}^{n\times r}$ and $V_{t=0}\in\mathbb{R}^{m\times r}$ have full rank and that $r\leq\text{max}(n,m)$.
```

## Remarks

- At such a width at least one of the two weight matrices can have rank $m$, so that no hidden unit is a combination of the others in that matrix.
