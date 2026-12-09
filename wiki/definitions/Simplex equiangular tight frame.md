---
type: definition
kind: object
summary: A set of equally spaced unit vectors in the hyperplane orthogonal to the all-ones vector, at the largest possible equal pairwise angle.
source: "[[papyan2020prevalence]]"
locator: "Definition 1"
review: source-checked
checked-by: "Claude Fable 5.2"
---

The **standard simplex equiangular tight frame** is the collection of $C$ points in $\mathbb{R}^C$ given by the columns of

$$M^\star = \sqrt{\frac{C}{C-1}}\left(I_C - \frac{1}{C}\mathbf{1}_C\mathbf{1}_C^\top\right).$$

Its columns have unit norm, every pair has inner product $-1/(C-1)$, and together they span the hyperplane orthogonal to the all-ones vector. A general **simplex equiangular tight frame** is the collection of columns of $M = \alpha U M^\star$, where $\alpha > 0$ is a scale and $U$ is a matrix with $C$ orthonormal columns, $U^\top U = I_C$, and at least $C$ rows.

> [!notation]
> - $C$ — the number of classes.
> - $M^\star$ — the matrix of the standard simplex equiangular tight frame.
> - $M$ — the matrix of a general simplex equiangular tight frame.
> - $\alpha$ — the scale of a simplex equiangular tight frame.
> - $U$ — a matrix with orthonormal columns.

```quote
A standard Simplex ETF is a collection of points in $\mathbb{R}^{C}$ specified by the columns of

$$\bm{M}^{\star}=\sqrt{\frac{C}{C-1}}\left(\bm{I}-\frac{1}{C}{\mathbbm{1}}{\mathbbm{1}}^{\top}\right),$$ (1)

where $\bm{I}\in\mathbb{R}^{C\times C}$ is the identity matrix, and ${\mathbbm{1}}_{C}\in\mathbb{R}^{C}$ is the ones vector. In this paper, we allow other poses, as well as rescaling, so the general Simplex ETF consists of the points specified by the columns of $\bm{M}=\alpha\bm{U}\bm{M}^{\star}\in\mathbb{R}^{p\times C}$, where $\alpha\in\mathbb{R}_{+}$ is a scale factor, and $\bm{U}\in\mathbb{R}^{p\times C}$ ($p\geq C$) is a partial orthogonal matrix ($\bm{U}^{\top}\bm{U}=\bm{I}$).
```

## Remarks

The points are the vertices of a regular simplex centred at the origin, rescaled so that each lies on the unit sphere. [[papyan2020prevalence]] allow a rotation and a scale, which is why the definition has $M$ as well as $M^\star$. That the columns of $M^\star$ have unit norm, the inner product $-1/(C-1)$ and the span named above follows from the formula and is not part of Definition 1. In the source the dimension of the space of features, the number of rows of $U$, is written `p`, and the number of classes `C`.
