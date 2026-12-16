---
type: definition
kind: quantity
aliases: [Gaussian manifold dimension, Manifold Gaussian dimension]
summary: "The angular spread of the Gaussian anchor point of a manifold shape around the Gaussian field: the anchor dimension in the limit of a small manifold, where it depends only on the shape."
source: "[[chung2018classification]]"
locator: "Section IV.5, Eq. (31)"
review: draft
---

Let $\mathcal{S}$ be the shape set of an [[Object manifold|object manifold]] in $\mathbb{R}^{D}$, let $\vec{t}$ be a $D$-dimensional Gaussian vector and let $\hat{s}_{g}(\vec{t})$ be the unit vector in the direction of the Gaussian anchor point $\tilde{s}_{g}(\vec{t})$. The **manifold Gaussian dimension** $D_{\mathrm{g}}$ is the mean squared projection of the Gaussian field on that direction:

$$D_{\mathrm{g}} = \left\langle \left( \vec{t} \cdot \hat{s}_{g}(\vec{t}) \right)^{2} \right\rangle_{\vec{t}} .$$

While the Gaussian radius $R_{\mathrm{g}}^2$ measures the total variance of the manifold, $D_{\mathrm{g}}$ measures its angular spread, and it is bounded by the affine dimension, $D_{\mathrm{g}} \le \langle \lVert \vec{t} \rVert^2 \rangle = D$. It is the dimension of the equivalent ball in the capacity of a high-dimensional manifold in the scaling regime: for the $D$-dimensional $\ell_1$ ball and for ring manifolds $D_{\mathrm{g}} = 2 \log D$, far below $D$, so a polytope or a smooth curve in a high-dimensional space is classified, to the accuracy of the theory, like a point in a space of $2 \log D$ effective dimensions.

```quote
Gaussian dimension: $D_{\text{g}}$, is defined by,

$$D_{\text{g}}=\left\langle\left(\vec{t}\cdot\hat{s}_{g}\left(\vec{t}\right)\right)^{2}\right\rangle_{\vec{t}}$$ [...]

where $\hat{s}_{g}$ is the unit vector in the direction of $\tilde{s}_{g}$. While $R_{\text{g}}^{2}$ measures the total variance of the manifold, $D_{\text{g}}$ measures the angular spread of the manifold, through the statistics of the angle between $\vec{t}$ and its Gaussian anchor point.
```

> [!notation]
> - $D_{\mathrm{g}}$ — the manifold Gaussian dimension: the mean squared projection of the Gaussian field on the direction of the Gaussian anchor point.
> - $\mathcal{S}$ — the shape set of the manifold, the set of its $D+1$ affine coordinates, as in [[chung2018classification]].
> - $\hat{s}_{g}(\vec{t})$ — the unit vector in the direction of the Gaussian anchor point $\tilde{s}_{g}(\vec{t})$.
> - $g$ — the support function of the shape $\mathcal{S}$; its subgradient at the unit direction $\hat{t}$ is the Gaussian anchor point, $\tilde{s}_{g}(\vec{t})=\nabla g_{\mathcal{S}}(\hat{t})$ (the source writes the support function `g_{S}`).
> - $\vec{t}$ — a $D$-dimensional Gaussian vector, the field induced on the basis directions of the manifold; $t_{0}$ the field along the translation direction.
> - $D$ — the affine dimension of a manifold, held fixed in the limit; its shape set $\mathcal{S}$ is the set of $D+1$ affine coordinates in [[chung2018classification]].

## Remarks

- The source writes the Gaussian anchor point as `\tilde{s}_{g}(\vec{t})`; this note keeps that symbol and writes the dimension as $D_{\mathrm{g}}$ as the source does.
- The Gaussian dimension is the [[Manifold anchor dimension (definition)|anchor dimension]] of a manifold in the limit of small size, where the anchor point no longer depends on the margin; the two coincide in the scaling regime $R_{\mathrm{g}} = O(D_{\mathrm{g}}^{-1/2})$ (Section IV.6 of the source).
- For an $\ell_2$ ellipsoid with principal radii $R_i$ it is $D_{\mathrm{g}} = (\sum_i R_i^2)^2 / \sum_i R_i^4$ (Eq. (45) of the source), the generalized participation ratio of the squared radii with exponent one.
- For a $D$-dimensional $\ell_1$ ball the Gaussian anchor point is the vertex of the component of $\vec{t}$ with the largest magnitude, which concentrates around $\sqrt{2 \log D}$, so $D_{\mathrm{g}} = 2 \log D$ (Section V.2 of the source); the same logarithmic dimension appears for ring manifolds (Section V.3).
- The Gaussian dimension is invariant under scaling the manifold by a global factor, and it is the dimension at which the capacity of a sparse-label ensemble is universal: the scaled sparsity — the fraction of positively labelled manifolds times $1 + R_{\mathrm{g}}^2$ — and $D_{\mathrm{g}}$ determine it (Section VI.2 of the source).