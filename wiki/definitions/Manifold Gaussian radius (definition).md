---
type: definition
kind: quantity
aliases: [Gaussian manifold radius, Manifold Gaussian radius]
summary: "The mean squared amplitude of the Gaussian anchor point of a manifold shape: the anchor radius in the limit of a small manifold, where it depends only on the shape and not on the margin."
source: "[[chung2018classification]]"
locator: "Section IV.5, Eq. (30)"
review: draft
---

Let $\mathcal{S}$ be the shape set of an [[Object manifold|object manifold]] in $\mathbb{R}^{D}$, and let $\vec{t}$ be a $D$-dimensional Gaussian vector. For a manifold of small size the anchor point $\tilde{s}(\vec{t})$ is the point of $\mathcal{S}$ that first touches a hyperplane normal to $-\vec{t}$ as it is translated from infinity towards the manifold — the subgradient $\nabla g_{\mathcal{S}}(\hat{t})$ of the support function — and does not depend on the field along the translation direction or on the margin. The **manifold Gaussian radius** $R_{\mathrm{g}}$ is the root mean squared amplitude of this Gaussian anchor point:

$$R_{\mathrm{g}}^{2} = \left\langle \left\lVert \tilde{s}_{g}(\vec{t}) \right\rVert^{2} \right\rangle_{\vec{t}} .$$

It measures the total variance of the manifold shape, weighted by the Gaussian measure of the directions, and with the [[Manifold Gaussian dimension (definition)|Gaussian dimension]] $D_{\mathrm{g}}$ it determines the capacity of a high-dimensional manifold through the effective margin $R_{\mathrm{g}}\sqrt{D_{\mathrm{g}}}$: in the scaling regime $R_{\mathrm{g}} = O(D_{\mathrm{g}}^{-1/2})$ the manifold is classified like a point at an effective margin, and the capacity falls to that of the affine subspace, $1/D$, once the manifold is large enough that the fully supporting regime contributes, $R_{\mathrm{M}} = O(1)$ and $D_{\mathrm{M}} \to D$ (Section IV.6 of the source). The Gaussian dimension is the angular spread of the same anchor points, defined in [[Manifold Gaussian dimension (definition)]].

```quote
Gaussian radius: denoted by $R_{\text{g}}$, measures the mean square amplitude of the Gaussian anchor point, $\tilde{s}_{g}(\vec{t})=\nabla g_{S}(\hat{t})$:

$$R_{\text{g}}^{2}=\left\langle\left\|\tilde{s}_{g}\left(\vec{t}\right)\right\|^{2}\right\rangle_{\vec{t}}$$ [...]

where the expectation is over $D$-dimensional Gaussian $\vec{t}$.
```

> [!notation]
> - $R_{\mathrm{g}}$ — the manifold Gaussian radius: the root mean squared amplitude of the Gaussian anchor point over $D$-dimensional Gaussian fields.
> - $\tilde{s}_{g}(\vec{t})$ — the Gaussian anchor point: the point of the shape $\mathcal{S}$ that first touches a hyperplane normal to $-\vec{t}$, the subgradient $\nabla g_{\mathcal{S}}(\hat{t})$ of its support function at the field direction; $\hat{s}$ the unit vector in its direction.
> - $\vec{t}$ — a $D$-dimensional Gaussian vector, the field induced on the basis directions of the manifold; $t_{0}$ the field along the translation direction.
> - $\mathcal{S}$ — the shape set of the manifold, the set of its $D+1$ affine coordinates, as in [[chung2018classification]].
> - $g$ — the support function of the shape $\mathcal{S}$; its subgradient at the unit direction $\hat{t}$ is the Gaussian anchor point, $\tilde{s}_{g}(\vec{t})=\nabla g_{\mathcal{S}}(\hat{t})$ (the source writes the support function `g_{S}`).
> - $\vec{v}$ — a direction in the affine subspace of the manifold, the argument of the support function; the anchor point is its subgradient.
> - $\vec{s}$ — a point of the shape $\mathcal{S}$ in the affine subspace; the support function takes the minimum of the projection over these points.
> - $D$ — the affine dimension of a manifold, held fixed in the limit; its shape set $\mathcal{S}$ is the set of $D+1$ affine coordinates in [[chung2018classification]].

## Remarks

- The source writes the Gaussian anchor point as `\tilde{s}_{g}(\vec{t})` and the support function as `g_{S}`; this note keeps those symbols and writes the radius as $R_{\mathrm{g}}$ as the source does.
- The Gaussian radius is the [[Manifold anchor radius (definition)|anchor radius]] of a manifold in the limit of small size: the anchor point then no longer depends on the field along the translation direction or on the margin, and the two quantities coincide (Section IV.5 of the source).
- For an $\ell_2$ ellipsoid with principal radii $R_i$ the Gaussian radius is $R_{\mathrm{g}}^{2} = \sum_i R_i^4 / \sum_i R_i^2$ (Eq. (44) of the source): the Gaussian measure weights the radii by $R_i^2$, so the largest radii dominate, unlike a uniform measure on the surface of the ellipsoid.
- For a $D$-dimensional $\ell_1$ ball of radius $R$ every point of the shape has norm $R$, so $R_{\mathrm{g}} = R$ (Section V.2 of the source).
- The Gaussian radius is invariant under scaling the manifold by a global factor, unlike the anchor radius; it is the size that sets the cross-over between the point-like and the subspace-like regimes of the [[Manifold capacity (definition)|manifold capacity]], at $R_{\mathrm{g}} \propto 1/\sqrt{D_{\mathrm{g}}}$ (Section V.3 of the source).