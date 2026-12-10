---
type: assumption
summary: For any few columns of the design matrix and any choice of signs, the affine span of those signed columns contains no other signed column.
axis: data
source: "[[pesme2023saddle]]"
locator: "Assumption 1"
review: draft
---

The training inputs are in **general position**. Write the design matrix as $X \in \mathbb{R}^{n \times d}$ and its columns as $\tilde x_j \in \mathbb{R}^n$, one per coordinate of the predictor. For any $k \le \min(n,d)$ and any choice of signs, the affine span of the $k$ signed columns $\pm \tilde x_{j_1}, \ldots, \pm \tilde x_{j_k}$ contains no signed column $\pm \tilde x_j$ with $j \notin \{j_1, \ldots, j_k\}$.

```quote
For any $k\leq\min(n,d)$ and arbitrary signs $\sigma_{1},\dots,\sigma_{k}\in\{-1,1\}$, the affine span of any $k$ points $\sigma_{1}\tilde{x}_{j_{1}},\dots,\sigma_{k}\tilde{x}_{j_{k}}$ does not contain any element of the set $\{\pm\tilde{x}_{j},j\neq j_{1},\dots,j_{k}\}$.
```

> [!notation]
> - $\tilde x_j$ — the $j$-th column of the design matrix $X$, the values of one input coordinate on the $n$ training examples.

## Remarks

- The condition is what makes the minimum $\ell_1$-norm solution of the regression problem unique: among the vectors that fit the labels, exactly one has the smallest $\ell_1$-norm ([[pesme2023saddle]], Section 2.1).
- It is the standard condition of the Lasso literature and is almost surely satisfied when the inputs are drawn from a continuous distribution ([[pesme2023saddle]], Section 2.1).
- The source writes the signs as `\sigma_{1},\dots,\sigma_{k}`. The wiki keeps $\sigma$ for a standard deviation, so the signs are written out.
