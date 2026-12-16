---
type: definition
kind: quantity
aliases: [Manifold anchor dimension, Anchor dimension]
summary: "The angular spread of the anchor point of the maximum-margin solution around the Gaussian field: the effective dimension at which a manifold enters its classification capacity."
source: "[[chung2018classification]]"
locator: "Section IV.4, Eq. (29)"
review: draft
---

Let $M^{\mu}$ be an [[Object manifold|object manifold]] with anchor point $\tilde{s}(\vec{t}, t_{0})$ in its $D$-dimensional affine subspace, and let $\hat{s}$ be the unit vector in its direction. The **manifold anchor dimension** $D_{\mathrm{M}}$ is the mean squared projection of the Gaussian field $\vec{t}$ on that direction:

$$D_{\mathrm{M}} = \left\langle \left( \vec{t} \cdot \hat{s}(\vec{t}, t_{0}) \right)^{2} \right\rangle_{\vec{t}, t_{0}} .$$

It measures the angular spread between the field and the anchor point, and it is bounded by the affine dimension, $D_{\mathrm{M}} \le \langle \lVert \vec{t} \rVert^{2} \rangle = D$: a manifold whose anchor points point along few directions of its subspace has a small anchor dimension, and a manifold that fills its subspace has $D_{\mathrm{M}} \to D$ in the large-manifold limit (Appendix C of the source). The anchor dimension is the dimension of the equivalent ball in the high-dimensional approximation of the capacity: a general high-dimensional manifold is classified like an $\ell_2$ ball of dimension $D_{\mathrm{M}}$ and radius $R_{\mathrm{M}}$. For small manifolds it tends to the [[Manifold Gaussian dimension (definition)|Gaussian dimension]] $D_{\mathrm{g}}$, which depends only on the shape of the manifold; for the $D$-dimensional $\ell_1$ ball and for ring manifolds $D_{\mathrm{g}} = 2 \log D$, far below $D$.

```quote
Manifold anchor dimension: $D_{\text{M}}$, is given by

$$D_{\text{M}}=\left\langle\left(\vec{t}\cdot\hat{s}(\vec{t,}t_{0})\right)^{2}\right\rangle_{\vec{t,}t_{0}}$$ [...]

where $\hat{s}$ is a unit vector in the direction of $\tilde{s}$. The anchor dimension measures the angular spread between $\vec{t}$ and the corresponding anchor point $\tilde{s}$ in $D$ dimensions.
```

> [!notation]
> - $D_{\mathrm{M}}$ — the manifold anchor dimension: the mean squared projection of the Gaussian field on the direction of the anchor point.
> - $\tilde{s}(\vec{t}, t_{0})$ — the Gaussian anchor point: the point of the shape $\mathcal{S}$ that first touches a hyperplane normal to $-\vec{t}$, the subgradient $\nabla g_{\mathcal{S}}(\hat{t})$ of its support function at the field direction; $\hat{s}$ the unit vector in its direction.
> - $\vec{t}$ — a $D$-dimensional Gaussian vector, the field induced on the basis directions of the manifold; $t_{0}$ the field along the translation direction.
> - $D$ — the affine dimension of a manifold, held fixed in the limit; its shape set $\mathcal{S}$ is the set of $D+1$ affine coordinates in [[chung2018classification]].
> - $q$ — an exponent in the generalized participation ratio of the anchor covariance: $D_{\mathrm{M}}$ uses $q = 1$, the conventional participation ratio $q = 2$.
> - $r$ — the global scaling factor of the manifold: every anchor point is multiplied by $r$ when the manifold is scaled by $r$ about its center.

## Remarks

- The source writes the anchor point as `\tilde{S}` in the affine coordinates and `\tilde{s}` for its intrinsic part; this note keeps those symbols and writes the dimension as $D_{\mathrm{M}}$ as the source does.
- The anchor dimension is a participation ratio of the anchor covariance: for $\ell_2$ ellipsoids its eigenvalues are $\lambda_i^2$ and $D_{\mathrm{M}}$ is the generalized participation ratio with exponent $q = 1$, where the conventional participation ratio uses $q = 2$ (Section V.1 of the source); see [[Participation ratio (definition)]].
- The anchor dimension is not invariant under scaling the manifold by a global factor $r$: $R_{\mathrm{M}}/r$ and $D_{\mathrm{M}} both change with $r$, reflecting the role of the fixed centers, while the Gaussian dimension $D_{\mathrm{g}}$ is invariant (Section V.1 of the source).
- It is the dimension that makes the capacity of a high-dimensional manifold fall to $1/D_{\mathrm{M}}$ when the manifold is large: the readout must lie orthogonal to the manifold directions, and the anchor dimension counts how many of them the solution cannot avoid.