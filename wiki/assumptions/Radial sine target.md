---
type: assumption
summary: The target is the radial sine function F_d of the squared norm with frequency proportional to the square root of the dimension.
axis: target
source: "[[bortolotto2026depth]]"
locator: "Corollary 1.4"
review: draft
---

The target is

$$F_{d}(x)=\sin\bigl(4\pi\sqrt{d}\,\lVert x\rVert^{2}\bigr),\qquad x\in\mathbb{R}^{d},$$

with $d$ even. The function depends on the input only through its squared Euclidean norm and oscillates at a scale proportional to $\sqrt{d}$.

```quote
There exist constants $\epsilon_{0}\in(0,1)$, $A\geq 1$, and $d_{1}\geq 1$ such that for every even $d\geq d_{1}$ and every $0<\epsilon\leq\epsilon_{0}$, setting [...] the function $$F_{d}(x)=\sin\bigl(4\pi\sqrt{d}\,\left\lVert x\right\rVert^{2}\bigr)$$ has the following properties:
```

> [!notation]
> - $F_{d}$ — the radial sine target on $\mathbb{R}^{d}$ at dimension $d$, as in the statement of Corollary 1.4.

## Remarks

- The source states the separation for even $d$ above a threshold $d_1$, and the target has a different frequency at each dimension.
- The target is smooth and radial, and it is evaluated in $L^2$ of the standard Gaussian measure of [[Standard Gaussian measure on inputs]].
