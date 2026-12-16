---
type: definition
kind: quantity
aliases: [Principal angles, Angles between eigenspaces]
summary: "The angles between the column spaces of two orthonormal frames, read from the singular values of their inner-product matrix, and the norm of the sines of these angles."
source: "[[yu2014useful]]"
locator: "Section 1"
review: draft
---

Let $V$ and $\hat V$ be matrices with orthonormal columns, frames of the two subspaces whose angles are measured. The **principal angles between subspaces** of the two column spaces have cosines the singular values $c_1 \ge \dots \ge c_k$ of $\hat V^\top V$, all in $[0, 1]$: the $j$-th principal angle is $\cos^{-1} c_j$, where $k$ is the number of columns of the frames. Write $\operatorname{Sin}(\hat V, V)$ for the $k \times k$ matrix whose $j$-th diagonal entry is the sine of the $j$-th principal angle, and $\lVert \operatorname{Sin}(\hat V, V) \rVert_{\mathrm{F}}$ for its Frobenius norm.

The Frobenius norm of the sines obeys $\lVert \operatorname{Sin}(\hat V, V) \rVert_{\mathrm{F}}^2 = k - \lVert \hat V^\top V \rVert_{\mathrm{F}}^2$, as the proof of the source's Theorem 2 shows (the source's `d` in place of $k$). For a single unit vector $v$ and $\hat v$, the case $k = 1$, it is the sine of the angle between the two vectors, and with the orientation chosen so that $\hat v^\top v \ge 0$, the distance between the vectors obeys $\lVert \hat v - v \rVert \le \sqrt{2}\, \lVert \operatorname{Sin}(\hat v, v) \rVert$, as the source states after Theorem 1.

```quote
Recall that if $V,\hat{V}\in\mathbb{R}^{p\times d}$ both have orthonormal columns, then the vector of $d$ principal angles between their column spaces is given by $(\cos^{-1}\sigma_{1},\ldots,\cos^{-1}\sigma_{d})^{T}$, where $\sigma_{1}\geq\ldots\geq\sigma_{d}$ are the singular values of $\hat{V}^{T}V$. Let $\Theta(\hat{V},V)$ denote the $d\times d$ diagonal matrix whose $j$th diagonal entry is the $j$th principal angle, and let $\sin\Theta(\hat{V},V)$ be defined entrywise.
```

> [!notation]
> - $V$, $\hat V$ — the matrices whose columns are the eigenvectors of the block of indices from $r$ to $s$, of $\Sigma$ and of $\hat\Sigma$.
> - $v_j$ — the unit eigenvector of $\Sigma$ with eigenvalue $\mu_j$.
> - $\hat v_j$ — the unit eigenvector of $\hat\Sigma$ with eigenvalue $\hat\mu_j$.
> - $\mu_j$, $\hat\mu_j$ — the $j$-th largest eigenvalue of $\Sigma$ and of $\hat\Sigma$.
> - $r$, $s$ — the first and last index of the block of eigenvalues that the bound concerns.
> - $\operatorname{Sin}(\hat V, V)$ — the matrix whose diagonal entries are the sines of the principal angles between the column spaces of $\hat V$ and $V$. The source writes it `$\sin\Theta(\hat{V},V)$`.
> - $c_j$ — the $j$-th largest singular value of $\hat V^\top V$, the cosine of the $j$-th principal angle. The source writes it `$\sigma_j$`.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source states the definition of the principal angles in Section 1, the identity $\lVert \operatorname{Sin} \rVert_{\mathrm{F}}^2 = k - \lVert \hat V^\top V \rVert_{\mathrm{F}}^2$ in the proof of Theorem 2, and the vector inequality $\lVert \hat v - v \rVert \le \sqrt{2}\, \lVert \operatorname{Sin}(\hat v, v) \rVert$ after Theorem 1; the locator names the definition, and the Remarks and the statements that embed this note carry the other two.
- The angle between one-dimensional subspaces is the angle between the vectors up to sign. For eigenvectors, whose sign is arbitrary, the subspace — not the vector — is the object that a perturbation can control, which is why the Davis-Kahan theorems bound the angle and not the difference of the vectors.
- [[Largest principal angle]] is the cosine of the largest of these angles, measured between the nearest pair of directions of the two subspaces; it is a property, not a quantity, and is used by the pages on representation alignment.

## See also

- [[Symmetric matrix perturbation setting]] — the pair of matrices whose eigenspaces the angles compare.
