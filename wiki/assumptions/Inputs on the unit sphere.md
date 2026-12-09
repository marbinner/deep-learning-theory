---
type: assumption
summary: Every training input has norm one, and the inputs follow some distribution on the unit sphere.
axis: data
implies: ["[[Inputs in the unit ball]]"]
source: "[[cao2021understanding]]"
locator: "Section 3.2"
review: draft
---

The training inputs follow a distribution on the unit sphere $\mathbb{S}^d \subset \mathbb{R}^{d+1}$, so $\lVert x_i \rVert = 1$. The distribution is not restricted further.

```quote
the data inputs $\left\{\mathbf{x}_{i}\right\}_{i=1}^{n}$ are assumed to follow some unknown distribution $\tau$ on the unit sphere $\mathbb{S}^{d}\in\mathbb{R}^{d+1}$.
```

## Remarks

[[Inputs uniform on the unit sphere]] is the case of the uniform distribution, for which the eigenfunctions of a kernel that depends on the inner product alone are the spherical harmonics.
