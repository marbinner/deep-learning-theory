---
type: definition
kind: object
summary: "The perturbation of a symmetric matrix A by a symmetric matrix E is the sum A + E, with A viewed as the signal and E as the noise."
source: "[[tran2026regional]]"
locator: "Section 1.1"
review: draft
---

For real symmetric matrices $A \in \mathbb{R}^{N \times N}$ and $E \in \mathbb{R}^{N \times N}$, the **perturbation** of $A$ by $E$ is the matrix $\tilde{A} := A + E$. The matrix $A$ is the unperturbed or signal matrix, $E$ is the perturbation or noise, and the eigenvalues and eigenvectors of $\tilde{A}$ are the perturbed eigenvalues and eigenvectors.

```quote
Let $A$ and $E$ be symmetric real matrices of size $n$, and $\tilde{A}:=A+E$. We view $A$ as the signal (or ground-truth) matrix and $E$ as the noise.
```

> [!notation]
> - $A$ — the unperturbed symmetric matrix.
> - $E$ — the symmetric perturbation added to $A$.
> - $\tilde{A}$ — the perturbed matrix $A + E$.
> - $N$ — the number of rows and columns of these matrices.

## Remarks

- The source writes the matrix size as `n`, which is the number of samples in the wiki's notation; this note writes $N$ for the matrix size.
