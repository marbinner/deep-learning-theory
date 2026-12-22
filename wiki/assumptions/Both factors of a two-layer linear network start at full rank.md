---
type: assumption
summary: Each of the two weight matrices of a two-layer linear network has, at initialization, the largest rank that its shape allows.
axis: initialization
source: "[[marcotte2026intrinsic]]"
locator: "Theorems 3.8 and 3.9"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

At initialization, the two weight matrices of a [[deep linear network (definition)|linear network]] with $L = 2$ and width $m$ satisfy

$$\operatorname{rank} W^{(2)} = \min(c, m) , \qquad \operatorname{rank} W^{(1)} = \min(m, d) .$$

```quote
Assume that both $U_{t=0}\in\mathbb{R}^{n\times r}$ and $V_{t=0}\in\mathbb{R}^{m\times r}$ have full rank and that $r\leq\text{max}(n,m)$.
```

## Remarks

- Weights drawn from a distribution with a density meet it with probability one. A start with one factor equal to zero does not.
- For a width above both $c$ and $d$ the condition says that the two matrices have full row rank for the output and full column rank for the input, which is how [[tao2026when]] states it.
