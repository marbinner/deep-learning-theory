---
type: definition
kind: quantity
summary: The Shannon entropy of the normalized singular values of a matrix, a continuous measure of its rank.
source: "[[huh2023low]]"
locator: "Definition 2.1"
models: ["[[Matrix factorization]]"]
review: draft
---

Let $E$ be a matrix with singular values $s_1 \ge s_2 \ge \cdots \ge 0$ and let $\bar{s}_i = s_i / \sum_j s_j$ be them normalized to sum to one. The **effective rank** of $E$ is the spectral entropy of the normalized singular values,

$$\rho(E) = -\sum_i \bar{s}_i \log \bar{s}_i .$$

It is maximized, at $\log$ of the number of non-zero singular values, when they are all equal, and minimized, at $0$, when one singular value carries all of the mass. It is at most the rank of $E$.

```quote
For any matrix $A\in\mathbb{R}^{m\times n}$, the effective rank $\rho$ is defined as the Shannon entropy of the normalized singular values: [...] where $\bar{\sigma}_{i}=\sigma_{i}/\sum_{j}\sigma_{j}$ are normalized singular values, such that $\sum_{i}\bar{\sigma}_{i}=1$. Also referred to as the spectral entropy.
```

> [!notation]
> - $E$ — the matrix whose effective rank is defined.
> - $s_i$ — the $i$-th largest singular value of a matrix.
> - $\bar{s}_i$ — the $i$-th singular value normalized by the sum of all of them.
> - $\rho$ — the effective rank: the spectral entropy of the normalized singular values.

## Remarks

- The source takes the definition from Roy and Vetterli 2007, who exponentiate the entropy; the source drops the exponentiation "without loss of generality" ([[huh2023low]], Definition 2.1). [[razin2020implicit]] keep the exponentiation, so their effective rank is the exponential of $\rho$ here.
- The measure reads the distribution of the singular values, not the count of the non-zero ones: a matrix whose smallest singular values are tiny but non-zero has full rank and a low effective rank ([[huh2023low]], Appendix A).
- The source compares it with the thresholded rank, the stable rank and the nuclear norm, and reports that the thresholded rank is sensitive to its threshold and the nuclear norm is not invariant to rescaling (Appendix D of [[huh2023low]]).
- This is the effective rank of a matrix, not to be confused with [[Effective rank of a covariance]], which measures the tail of a covariance's eigenvalues.
- The sources write the singular values as `\sigma_i`; this wiki reserves $\sigma$ for standard deviations, so this note writes them $s_i$.
