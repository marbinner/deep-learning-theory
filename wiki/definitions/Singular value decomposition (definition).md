---
type: definition
kind: object
summary: The factorization of a real matrix into two orthogonal matrices and a diagonal matrix of singular values, which is the form in which a matrix is read as a sum of rank-one terms.
source: "[[martin2012extraordinary]]"
locator: "Theorem 1"
review: draft
---

Let $A \in \mathbb{R}^{n \times p}$ be a real matrix. Its **singular value decomposition** is a factorization

$$A = U D V^\top,$$

where $U \in \mathbb{R}^{n \times n}$ and $V \in \mathbb{R}^{p \times p}$ are orthogonal, $U U^\top = V V^\top = I$, and $D \in \mathbb{R}^{n \times p}$ is diagonal with $r = \operatorname{rank}(A)$ leading positive diagonal entries and every other entry zero. The $\min(n, p)$ diagonal entries of $D$ are the **singular values** $s_1 \ge s_2 \ge \dots \ge s_{\min(n,p)} \ge 0$ of $A$, of which the first $r$ are positive, and the columns $u_i$ of $U$ and $v_i$ of $V$ are its left and right **singular vectors**. The singular values are the square roots of the nonzero eigenvalues of $A A^\top$ and of $A^\top A$.

```quote
Any matrix $A\in\mathbb{R}^{m\times n}$ can be factored into a singular value decomposition (SVD), $$A=USV^{T}\,,$$ where $U\in\mathbb{R}^{m\times m}$ and $V\in\mathbb{R}^{n\times n}$ are orthogonal matrices (i.e., $UU^{T}=VV^{T}=I$) and $S\in\mathbb{R}^{m\times n}$ is diagonal with $r=\mathrm{rank}(A)$ leading positive diagonal entries. The $p$ diagonal entries of $S$ are usually denoted by $\sigma_{i}$ for $i=1,\ldots,p$, where $p=\min\{m,n\}$, and $\sigma_{i}$ are called the singular values of $A$. The singular values are the square roots of the nonzero eigenvalues of both $AA^{T}$ and $A^{T}A$, and they satisfy the property $\sigma_{1}\geq\sigma_{2}\geq\dots\geq\sigma_{p}$.
```

> [!notation]
> - $A$ — the matrix that is decomposed.
> - $U$, $D$, $V$ — the three factors of the singular value decomposition of $A$.
> - $r$ — the rank of $A$, which is the number of its nonzero singular values.
> - $s_i$ — the $i$-th singular value of $A$, in decreasing order; the first $r$ are positive and the rest are zero.
> - $u_i$, $v_i$ — the $i$-th left and right singular vectors of $A$: the columns of $U$ and of $V$.

## Remarks

- The source writes the matrix as $A \in \mathbb{R}^{m \times n}$, its diagonal factor as `S`, the singular values as `\sigma_i`, and the number of entries on the diagonal of `S` as `p = \min\{m,n\}`. This wiki writes the design matrix as $X \in \mathbb{R}^{n \times p}$, the diagonal factor as $D$, and the singular values as $s_i$, because $\sigma$ is a standard deviation here and $S$ is the training sample.
- The decomposition has $r$ positive entries on the diagonal of $D$ and $\min\{n,p\} - r$ zeros after them; the singular values beyond the $r$-th are therefore zero and carry no direction.
