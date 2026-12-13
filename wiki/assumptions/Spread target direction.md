---
type: assumption
summary: "The direction of the target is spread: no single coordinate carries more than a constant over the square root of the dimension of it."
axis: target
source: "[[young2026when]]"
locator: "Section 3"
models: ["[[Single-index models]]"]
review: draft
---

A unit vector $v_\star$ is **spread** when $\sqrt d\, \lVert v_\star \rVert_\infty \le B_{\mathrm{spread}}$ for a constant that does not grow with $d$: no single coordinate of the target direction carries more than a constant over the square root of the dimension. The source uses spread, incoherent and delocalized interchangeably for such vectors, and writes the constant `B`; this wiki writes $B$ for the batch size, so the spread constant carries a subscript here.

```quote
A vector is $B$-spread if $\sqrt{d}\,\|\cdot\|_{\infty}\leq B$. We use spread, incoherent, and delocalized interchangeably. Labels are realizable, $y=\sigma(w^{*\top}x)$ for $w^{*}\in\mathbb{S}^{d-1}$.
```

> [!notation]
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $B_{\mathrm{spread}}$ — the spread parameter: the constant with which $\sqrt d$ times the largest coordinate of the direction is bounded. The source writes it `B`.
> - $c_0$ — the threshold on the fourth-moment norm of the target direction, the dimension-free replacement for the spread condition under symmetric laws.

## Remarks

- Spread is a condition on the target direction, stated by the source with its input assumptions: it rules out targets concentrated on a vanishing number of coordinates, which can break the Gaussian rate of learning.
- The iterates of spherical online SGD inherit spread from the initialization and the target: a uniform start and a spread target keep every coordinate of the parameter at the initialization scale over the whole run, so the condition is preserved along the trajectory of the analyses that use it.
- For symmetric input laws the spread requirement can be replaced by the dimension-free condition $\lVert v_\star \rVert_4^4 \le c_0$ on the fourth-moment norm of the direction.
- The source writes the direction `w^*` and the spread constant `B`; this note writes $v_\star$ for the direction, as the single-index definition does, and $B_{\mathrm{spread}}$ for the constant.