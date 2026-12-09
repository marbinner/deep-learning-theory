---
type: assumption
summary: Training inputs are drawn from the uniform distribution on the unit sphere, so each has norm one.
axis: data
implies: ["[[Inputs on the unit sphere]]", "[[Inputs uniform on a compact manifold]]"]
source: "[[basri2019convergence]]"
locator: "Section 3.1 and Theorem 1"
review: draft
---

The training inputs are drawn from the uniform distribution on the unit sphere,

$$x_i \sim \operatorname{Unif}(\mathbb{S}^d),$$

so $\lVert x_i\rVert=1$ and $x_i\in\mathbb{R}^{d+1}$. The sphere is $d$-dimensional because it is the boundary of the unit ball in $\mathbb{R}^{d+1}$.

## Remarks

This is not the radius-$\sqrt{d}$ convention of [[Inputs uniform on the sphere]]: there the inputs lie in $\mathbb{R}^d$, here they are normalized to unit length. Cao et al. use the same unit-sphere convention as here.