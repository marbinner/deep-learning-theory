---
type: definition
kind: quantity
summary: The normalized traces of products of the attention matrices of a model, one for every finite word of matrices; they describe the joint spectrum of the trained matrices and the teacher.
source: "[[xu2026highdimensional]]"
locator: "Section 3.1, Eq. (8)"
uses: ["[[Attention-indexed model]]"]
review: draft
---

For attention matrices $A_1,\dots,A_M\in\mathbb R^{d\times d}$ and a word $\kappa=(k_1,k_2,\dots)$ of finitely many indices, the **joint spectral moment** of the word is

$$\mu_\kappa=\frac1d\operatorname{tr}\left[A_{k_1}A_{k_2}\cdots\right],$$

the normalized trace of the product of the matrices in the order of the word. The length $\lvert\kappa\rvert$ of the word is the **degree** of the moment. The moments of degree two are written $q_{kl}=\mu_{(k,l)}$.

```quote
Define $S_{k}^{(n)}=W_{k}^{(n)}(W_{k}^{(n)})^{\top}$ and, for any multi-index $\alpha=(k_{1},\ldots,k_{w})$, [...] In particular, $q_{kl}=\mu_{(k,l)}$ denotes the second-order moment matrix.
```

> [!notation]
> - $A_k$ — the $k$-th attention matrix.
> - $M$ — the number of attention matrices, trained and fixed together.
> - $\kappa$ — a word of indices of attention matrices; $\lvert\kappa\rvert$ is its length, the degree of the moment.
> - $\mu_\kappa$ — the joint spectral moment of the word $\kappa$.
> - $q$ — the matrix of the moments of degree two, with entries $q_{kl}$.

## Remarks

- The moments of words with a single index are the moments of the eigenvalue distribution of one matrix. Mixed words say how the eigenvectors of two matrices are placed relative to each other.
- For an [[Untied attention matrix|untied matrix]], a product of two trained factors, the words also contain the transpose of the matrix and the Gram matrices of the two factors (Eq. 26).
- The source writes the word as `α` and its length as `w`.
