---
type: assumption
summary: The target matrix is symmetric positive semidefinite and is fitted by a factorization into a matrix times its transpose, under a convex loss.
axis: architecture
source: "[[li2021towards]]"
locator: "Section 3 and Section 5"
models: ["[[Matrix factorization]]"]
review: draft
---

The target matrix $W^\star$ of [[matrix factorization regression]] is symmetric positive semidefinite, and it is fitted through the factorization

$$W = U U^\top, \qquad U \in \mathbb{R}^{d \times d},$$

by minimizing a convex loss $f(W)$ over $U$. The factorization is square: $U$ has as many columns as rows, so the product can reach every positive semidefinite matrix of rank at most $d$.

```quote
For this, we parameterize ${\bm{W}}$ as ${\bm{W}}={\bm{U}}{\bm{U}}^{\top}$ for ${\bm{U}}\in\mathbb{R}^{d\times r}$ and optimize $\mathcal{L}({\bm{U}}):=\frac{1}{2}f({\bm{U}}{\bm{U}}^{\top})$. [...] Note that matrix factorization in the general case can be reduced to this symmetric case
```

## Remarks

- This is the setting of [[li2021towards]]: symmetric positive semidefinite targets, a square factorization $W = UU^\top$, and a convex loss $f$. It is the same parameterization as [[Matrix factorization regression]] with $r = d$.
- The square factorization matters for their Theorem 6.4: the basin they construct around the rank-1 minimizer lives in the manifold of rank-1 positive semidefinite matrices.
- The convex loss is in the product matrix $W$; the objective in the factor $U$ is not convex.
