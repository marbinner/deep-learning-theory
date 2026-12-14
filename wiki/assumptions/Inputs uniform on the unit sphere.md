---
type: assumption
summary: Training inputs are drawn from the uniform distribution on the unit sphere, so each has norm one.
axis: data
implies: ["[[Inputs on the unit sphere]]", "[[Inputs uniform on a compact manifold]]"]
source: "[[basri2019convergence]]"
locator: "Section 3.2 and Theorem 1"
review: draft
---

The training inputs are drawn from the uniform distribution on the unit sphere,

$$x_i \sim \operatorname{Unif}(\mathbb{S}^d),$$

so $\lVert x_i\rVert=1$ and $x_i\in\mathbb{R}^{d+1}$. The sphere is $d$-dimensional because it is the boundary of the unit ball in $\mathbb{R}^{d+1}$.

```quote
Let the training data consist of $n$ pairs $\{\mathbf{x}_{i},y_{i}\}_{i=1}^{n}$, $\mathbf{x}_{i}\in\mathbb{S}^{d}$ and $y_{i}\in\mathbb{R}$. [...] As is noted in [23], when the training data distributes uniformly on a hypersphere the eigenvectors of $H^{\infty}$ are the spherical harmonics. [...] Suppose the training data $\{\mathbf{x}_{i}\}_{i=1}^{n}$ is distributed uniformly in $\mathbb{S}^{d}$, then $H^{\infty}$ forms a convolution matrix in $\mathbb{S}^{d}$.
```

## Remarks

- This is not the radius-$\sqrt{d}$ convention of [[Inputs uniform on the sphere]]: there the inputs lie in $\mathbb{R}^d$, here they are normalized to unit length. Cao et al. place their inputs on the same unit sphere; their general results allow any distribution on it, and uniformity is their special case ([[Inputs on the unit sphere]]).
- Section 3.1 of the source assumes only that each input lies on the sphere, of norm one and written `$\mathbf{x}\in\mathbb{S}^{d}$`; the uniform distribution is what Section 3.2 and Theorem 1 assume, and it is what makes the [[Spherical harmonics]] the eigenvectors of the kernel, so that each frequency is one direction of the dynamics.
