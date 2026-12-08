---
type: definition
summary: A set of equally spaced unit vectors in the hyperplane orthogonal to the all-ones vector, at the largest possible equal pairwise angle.
source: "[[papyan2020prevalence]]"
locator: "Definition 1"
review: draft
---

A **simplex equiangular tight frame** is a collection of $C$ points in $\mathbb{R}^C$, given by the columns of

$$M^\star = \sqrt{\frac{C}{C-1}}\left(I_C - \frac{1}{C}\mathbf{1}_C\mathbf{1}_C^\top\right).$$

Its columns have unit norm, every pair has inner product $-1/(C-1)$, and together they span the hyperplane orthogonal to the all-ones vector. A simplex equiangular tight frame in general position is the collection of columns of $M = \alpha U M^\star$, where $\alpha > 0$ is a scale and $U$ has orthonormal columns.

> [!notation]
> - $C$ — the number of classes.
> - $M^\star$ — the matrix of the standard simplex equiangular tight frame.
> - $M$ — the matrix of a simplex equiangular tight frame in general position.
> - $\alpha$ — the scale of a simplex equiangular tight frame.
> - $U$ — a matrix with orthonormal columns.

## Remarks

The points are the vertices of a regular simplex centred at the origin, rescaled so that each lies on the unit sphere. [[papyan2020prevalence]] allow a rotation and a scale, which is why the definition has $M$ as well as $M^\star$. In the source the ambient dimension is written `p` and the number of classes `C`.
