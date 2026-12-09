---
type: definition
kind: object
summary: Fitting a positive semidefinite matrix, written as a product of a factor with its transpose, to linear measurements of the matrix by gradient methods on the factor.
axis: [architecture, objective]
source: "[[gunasekar2017implicit]]"
locator: "Section 2, Eq. (2)"
review: draft
---

Let $A_1, \dots, A_k$ be symmetric matrices of size $D \times D$, let $v \in \mathbb{R}^k$ be a vector of measurements, and let $\mathcal{A}$ be the linear operator with $\mathcal{A}(Z)_i = \langle A_i, Z \rangle$. **Matrix factorization regression** fits a positive semidefinite matrix $Z = UU^\top$, with $U \in \mathbb{R}^{D \times r}$, by minimizing

$$\lVert \mathcal{A}(UU^\top) - v \rVert^2 .$$

The **nuclear norm** $\lVert Z \rVert_\star$ is the sum of the singular values of $Z$.

> [!notation]
> - $A_i$ — the $i$-th measurement matrix, a symmetric matrix of size $D \times D$.
> - $D$ — the side length of the matrix being recovered.
> - $v$ — the vector of measurements.
> - $\mathcal{A}$ — the linear operator that maps a matrix to its measurements.
> - $Z$ — the positive semidefinite matrix being recovered.
> - $U$ — the factor matrix, with $Z = UU^\top$.
> - $r$ — the number of columns of $U$: the factorization dimension.

## Remarks

- When $r = D$, the factorization imposes no rank constraint beyond positive semidefiniteness.
- The source writes `X` for the matrix, `n` for its side length, `d` for the factorization dimension and `m` for the number of measurements. This page uses $Z$, $D$, $r$ and $k$ to avoid the symbols that the wiki reserves for the training inputs and the sizes of a learning problem.
