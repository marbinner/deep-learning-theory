---
type: definition
kind: object
summary: Recovering a low-rank matrix through a product of factors, fitted to linear measurements of the matrix by a method on the factors, rather than to the matrix itself.
source: "[[gunasekar2017implicit]]"
locator: "Section 2, Eq. (2)"
review: draft
---

**Matrix factorization** writes the unknown matrix $Z \in \mathbb{R}^{D \times D}$ as a product of factors and fits the factors, not the matrix. With a factor $U \in \mathbb{R}^{D \times r}$ and its transpose, the model is $Z = UU^\top$, and the measurements are linear in $Z$: $v_i = \langle A_i, Z \rangle$ for symmetric measurement matrices $A_1, \dots, A_k$ and a vector of measurements $v$. Fitting is done on the factor, by minimizing

$$\lVert \mathcal{A}(UU^\top) - v \rVert^2 , \qquad \mathcal{A}(Z)_i = \langle A_i, Z \rangle .$$

```quote
Instead of working on $X$ directly, we will study a factorization $X=UU^{\top}$. We can write (1) equivalently as optimization over $U$ as, [...] (2) When $d<n$, this imposes a constraint on the rank of $X$, but we will be mostly interested in the case $d=n$, under which no additional constraint is imposed on $X$ (beyond being p.s.d.) and (2) is equivalent to (1).
```

The number of parameters of the factorization is $p = Dr$, and it can exceed the number of measurements $k$: the problem is then underdetermined, with many matrices $Z$ that fit the measurements.

> [!notation]
> - $D$ — the side length of the matrix being recovered.
> - $r$ — the number of columns of the factor $U$: the factorization dimension.
> - $Z$ — the matrix being recovered, $Z = UU^\top$.
> - $U$ — the factor matrix.
> - $V$ — a second factor matrix, in the product $UV^\top$ of the Remarks.
> - $A_i$ — the $i$-th measurement matrix, symmetric of size $D \times D$.
> - $v$ — the vector of measurements.
> - $\mathcal{A}$ — the linear operator that maps a matrix to its vector of measurements, $\mathcal{A}(Z)_i = \langle A_i, Z \rangle$.

## Remarks

- When $r = D$, the product imposes no rank constraint beyond the positive semidefiniteness of $UU^\top$: every positive semidefinite matrix is such a product, and the model is [[Matrix factorization regression|matrix factorization regression]] with a full-size factor. When $r < D$ the product is constrained to rank at most $r$.
- The matrix may also be written as a product of two different factors, $Z = U V^\top$, as in asymmetric problems such as matrix completion. [[gunasekar2017implicit]] observe that the conjecture of their Section 3 extends to this case: gradient flow on $(U, V)$ of an asymmetric problem is equivalent to gradient flow on the positive semidefinite factorization of the enlarged matrix $\begin{bmatrix} W & X \\ X^\top & Z \end{bmatrix}$ on which their operator acts symmetrically on the off-diagonal blocks (Sections 2 and 3).
- The source writes `X` for the matrix, `n` for its side length, `d` for the factorization dimension and `m` for the number of measurements. This page uses $Z$, $D$, $r$ and $k$, as [[Matrix factorization regression]] does.