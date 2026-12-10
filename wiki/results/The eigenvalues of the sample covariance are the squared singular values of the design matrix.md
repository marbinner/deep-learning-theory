---
type: result
summary: The singular values of a design matrix are the square roots of the nonzero eigenvalues of its Gram matrix, so the sample covariance has the squared singular values divided by the number of samples as its eigenvalues.
rigor: proved
kind: corollary
provenance: published
source: "[[martin2012extraordinary]]"
locator: "Theorem 1"
about: ["[[Singular value decomposition]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Singular value decomposition (definition)]]"]
review: draft
---

Let $X \in \mathbb{R}^{n \times p}$ be a design matrix with the [[singular value decomposition (definition)|singular value decomposition]] $X = U D V^\top$ of rank $r$, with positive singular values $s_1 \ge \dots \ge s_r > 0$. The singular values are the square roots of the nonzero eigenvalues of $X^\top X$, so $X^\top X$ has the eigenvalues $s_1^2 \ge \dots \ge s_r^2 > 0$ and $p - r$ further eigenvalues equal to zero. Dividing by the number of samples, the sample covariance $X^\top X / n$ has the eigenvalues

$$\frac{s_1^2}{n} \ge \frac{s_2^2}{n} \ge \dots \ge \frac{s_r^2}{n} > 0 .$$

```quote
The singular values are the square roots of the nonzero eigenvalues of both $AA^{T}$ and $A^{T}A$, and they satisfy the property $\sigma_{1}\geq\sigma_{2}\geq\dots\geq\sigma_{p}$.
```

## Proof

From $X = U D V^\top$ and $U^\top U = I$,

$$X^\top X = V D^\top U^\top U D V^\top = V (D^\top D) V^\top .$$

The matrix $D^\top D$ is $p \times p$ and diagonal, with $s_1^2, \dots, s_r^2$ on its first $r$ diagonal entries and zeros elsewhere, so the last display is an eigendecomposition of $X^\top X$ with eigenvectors the columns of $V$, which are the right singular vectors $v_1, \dots, v_r$. Multiplying a matrix by the scalar $1/n$ multiplies its eigenvalues by $1/n$ and leaves its eigenvectors as they are, which gives the statement. The source states that the singular values are the square roots of the nonzero eigenvalues of $A^\top A$; the identification of the eigenvectors and the division by $n$ are derived here.

## Remarks

- The source states the fact for a general matrix $A$ and its Gram matrix $A^\top A$, and it says nothing about the eigenvectors of $A^\top A$ or about a sample covariance. The eigenvectors and the division by the number of samples are read off $X = U D V^\top$ in the proof.
- The same argument applied to $X X^\top$ gives the eigenvalues $s_i^2$ of the $n \times n$ Gram matrix, with eigenvectors the left singular vectors $u_i$.
- The eigenvalues of the sample covariance are therefore the squares of the singular values, scaled by one number. A statement about the spectrum of the sample covariance, such as [[The empirical spectrum of an isotropic sample covariance follows the Marchenko-Pastur law]], is a statement about the singular values of the design matrix.
