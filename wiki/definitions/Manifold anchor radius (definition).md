---
type: definition
kind: quantity
aliases: [Manifold anchor radius, Anchor radius]
summary: "The mean squared length of the anchor point of the maximum-margin solution: the radius at which the geometry of a manifold enters its classification capacity."
source: "[[chung2018classification]]"
locator: "Section IV.4, Eq. (28)"
review: draft
---

Let $M^{\mu}$ be an [[Object manifold|object manifold]] with shape set $\mathcal{S}$ in $\mathbb{R}^{D+1}$, and let $\tilde{s}(\vec{t}, t_{0})$ be its **anchor point**: the point of the convex hull of $\mathcal{S}$ that the maximum-margin solution selects for the Gaussian field $(\vec{t}, t_{0})$ induced on its affine subspace (Eq. (20) of [[chung2018classification]]). The **manifold anchor radius** $R_{\mathrm{M}}$ is the root mean squared length of the anchor point over the Gaussian fields:

$$R_{\mathrm{M}}^{2} = \left\langle \left\lVert \tilde{s}(\vec{t}, t_{0}) \right\rVert^{2} \right\rangle_{\vec{t}, t_{0}} .$$

It measures the extent of the manifold in the directions that the readout actually feels: two manifolds with the same affine dimension but different anchor radii have different capacities, and the anchor radius is what decides how much of the capacity the size of the manifold costs. It depends on the imposed margin $\kappa$ as well as on the geometry, because the anchor point depends on $t_{0} - \kappa$. For a manifold of small size, $R_{\mathrm{M}}$ tends to the [[Manifold Gaussian radius (definition)|Gaussian radius]] $R_{\mathrm{g}}$, which depends only on the shape $\mathcal{S}$ and not on the margin.

```quote
Manifold anchor radius: denoted $R_{\text{M}}$, is defined by the mean squared length of $\tilde{s}(\vec{t},t_{0})$,

$$R_{\text{M}}^{2}=\left\langle\left\|\tilde{s}(\vec{t},t_{0})\right\|^{2}\right\rangle_{\vec{t,}t_{0}}$$ [...]
```

> [!notation]
> - $R_{\mathrm{M}}$ — the manifold anchor radius: the root mean squared length of the anchor point over the Gaussian fields $(\vec{t}, t_{0})$.
> - $\tilde{s}(\vec{t}, t_{0})$ — the Gaussian anchor point: the point of the shape $\mathcal{S}$ that first touches a hyperplane normal to $-\vec{t}$, the subgradient $\nabla g_{\mathcal{S}}(\hat{t})$ of its support function at the field direction; $\hat{s}$ the unit vector in its direction.
> - $\vec{t}$ — a $D$-dimensional Gaussian vector, the field induced on the basis directions of the manifold; $t_{0}$ the field along the translation direction.
> - $\vec{T}$ — the $D+1$-dimensional Gaussian vector of the mean-field equations, the part of the field variability due to the quenched randomness of the other manifolds' basis vectors and of the labels.
> - $D$ — the affine dimension of a manifold, held fixed in the limit; its shape set $\mathcal{S}$ is the set of $D+1$ affine coordinates in [[chung2018classification]].
> - $\mathcal{S}$ — the shape set of the manifold, the set of its $D+1$ affine coordinates, as in [[chung2018classification]].
> - $\operatorname{conv}$ — the convex hull of a set: the smallest convex set that contains it.
> - $\kappa$ — the margin required of every training pattern in the constraints; the source writes it `\kappa`.

## Remarks

- The source writes the anchor point as `\tilde{S}` in the affine coordinates and `\tilde{s}` for its intrinsic part, and the Gaussian vector as `(\vec{t}, t_{0})`; this note keeps those symbols, and writes the radius as $R_{\mathrm{M}}$ as the source does.
- The anchor point is not a fixed point of the manifold: for a fixed manifold its location varies with the random orientations of the other manifolds, through the Gaussian vector $\vec{T}$ (Section III.3 of the source), so the anchor radius is a statistical measure of the manifold against the ensemble, not a geometric invariant of it.
- For $\ell_2$ ellipsoids with principal radii $R_{i}$ the anchor radius is computed in closed form (Eqs. (42) and (47) of the source); in the scaling regime $R_{\mathrm{g}} \ll 1$ it equals the Gaussian radius $R_{\mathrm{g}} = \sqrt{\sum_i R_i^4 / \sum_i R_i^2}$.
- The anchor radius is the radius of the equivalent ball in the high-dimensional approximation of the source, Eq. (33) there (shown in Appendix B): a general high-dimensional manifold is classified, to the accuracy of that approximation, like an $\ell_2$ ball of radius $R_{\mathrm{M}}$ and dimension $D_{\mathrm{M}}$.
- The definition belongs to the manifold-geometry programme of [[chung2018classification]]: the anchor radius and the [[Manifold anchor dimension (definition)|anchor dimension]] are the two numbers that, together, determine the capacity of a high-dimensional manifold.