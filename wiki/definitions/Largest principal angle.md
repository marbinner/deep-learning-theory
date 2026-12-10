---
type: definition
kind: quantity
summary: The angle between two subspaces, measured by the smallest singular value of the product of their orthonormal bases.
source: "[[kumar2022fine]]"
locator: "Definition 3.2"
review: draft
---

The **largest principal angle** between subspaces $\mathcal{A}$ and $\mathcal{Q}$ of $\mathbb{R}^d$ has cosine

$$\cos\theta_{\max}(\mathcal{A},\mathcal{Q})=\sigma_{q}(E^\top J),$$

where the columns of $E$ and $J$ are orthonormal bases of $\mathcal{A}$ and $\mathcal{Q}$, $q=\min(\dim\mathcal{A},\dim\mathcal{Q})$, and $\sigma_q$ is the $q$-th largest singular value. The value does not depend on the choice of bases.

```quote
Let $A$ and $B$ be arbitrary subspaces, and $E$ and $F$ be matrices with orthonormal columns than span $A$ and $B$ respectively, with $r=\min(\dim(A),\dim(B))$. Then $\cos\theta_{\mathsf{max}}(A,B)=\sigma_{r}(E^{\top}F)$, which is the $r$-th largest singular value of $E^{\top}F$.
```

> [!notation]
> - $\theta_{\max}$ — the largest principal angle.
> - $\mathcal{A}$, $\mathcal{Q}$ — subspaces of $\mathbb{R}^d$.
> - $E$ — a matrix whose columns are an orthonormal basis of $\mathcal{A}$.
> - $J$ — a matrix whose columns are an orthonormal basis of $\mathcal{Q}$.
> - $q$ — the smaller of the dimensions of the two subspaces.

## Remarks

- The cosine is zero when the subspaces are orthogonal, and one when one contains the other. A nonzero cosine is the non-degeneracy condition of the source's theorems.
- The source writes the subspaces as `A` and `B` and the smaller dimension as `r`. This note writes the subspaces calligraphically, and the smaller dimension as $q$, so that `r` can stand for the dimension of the representation in [[Task diversity]].