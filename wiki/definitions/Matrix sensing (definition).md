---
type: definition
kind: object
summary: Recovering a matrix of rank at most r from linear measurements of it, by nuclear norm minimization or by fitting a factorization to the measurements.
axis: [data, target]
source: "[[recht2010guaranteed]]"
locator: "Section 3, problem (3.1)"
review: draft
---

**Matrix sensing** is the problem of recovering a matrix $Z^\star \in \mathbb{R}^{D_1 \times D_2}$ of rank at most $r$ from $k$ linear measurements of it. The measurements are $v_i = \langle A_i, Z^\star \rangle$ for measurement matrices $A_1, \dots, A_k$ of the same size, written $v = \mathcal{A}(Z^\star)$ for the linear operator $\mathcal{A}$ with $\mathcal{A}(Z)_i = \langle A_i, Z \rangle$. The number of measurements $k$ may be far smaller than $D_1 D_2$: a matrix of rank at most $r$ has $r(D_1 + D_2 - r)$ degrees of freedom, and the questions of the model are how many measurements suffice and by which method the matrix can be found.

The measurements define the affine set $\{Z : \mathcal{A}(Z) = v\}$, and a recovery method selects one of its members. Two are studied. Nuclear norm minimization selects the member of smallest nuclear norm, the sum of its singular values. [[Matrix factorization regression]] writes the matrix as a product $Z = U U^\top$ of a factor and fits the factor to the measurements by a method of its own.

```quote
Let us now turn to the central problem analyzed in this paper. Let $\mathcal{A}:\mathbb{R}^{m\times n}\rightarrow\mathbb{R}^{p}$ be a linear map and let $X_{0}$ be a matrix of rank $r$. Set $b:=\mathcal{A}(X_{0})$, and define the convex optimization problem $$X^{*}:=\arg\min_{X}\|X\|_{*}\qquad\mbox{s.t.}\quad\mathcal{A}(X)=b.$$ (3.1)
```

> [!notation]
> - $Z^\star$ — the matrix to be recovered, of rank at most $r$.
> - $D_1$, $D_2$ — the numbers of rows and columns of the matrix.
> - $V$ — a second factor of the matrix, with $Z = U V^\top$ in the general case.
> - $G$ — an invertible $r \times r$ matrix that leaves the product $U V^\top$ unchanged when $U$ is replaced by $U G$ and $V$ by $V G^{-\top}$.

## Remarks

- The source writes the matrix as `X_0`, its numbers of rows and columns as `m` and `n`, and the number of measurements as `p`; this note writes $Z^\star$, $D_1$, $D_2$ and $k$, as the other notes on the model do, so that $n$ stays the number of training examples. The rank bound $r$ is the number of columns of the factor, as in [[Matrix factorization regression]].
- The positive semidefinite case is the one in which $D_1 = D_2 = D$ and $Z^\star$ is symmetric positive semidefinite; [[Low-rank positive semidefinite target matrix]] states it, and [[Matrix factorization regression]] is the model fitted in it.
- [[Matrix completion (definition)|Matrix completion]] is the special case in which each measurement matrix $A_i$ is the indicator of one entry, so that a subset of the entries of the matrix is observed. The measurement operator then depends on which entries are observed, and the results for it are stated separately.
- A rank-$r$ matrix has $r(D_1 + D_2 - r)$ degrees of freedom: a factorization $Z^\star = U V^\top$ with $U \in \mathbb{R}^{D_1 \times r}$ and $V \in \mathbb{R}^{D_2 \times r}$ has $r(D_1 + D_2)$ entries, and the factorization is unchanged when $U$ is replaced by $U G$ and $V$ by $V G^{-\top}$ for an invertible $r \times r$ matrix $G$, which removes $r^2$ of them.
