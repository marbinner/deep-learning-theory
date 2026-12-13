---
type: definition
kind: quantity
summary: "The squared Frobenius norm of a matrix over the square of its largest singular value: how many directions of its energy it spreads over, from 1 to its rank."
source: "[[yoon2026transformers]]"
locator: "Section 2, Notation"
review: draft
---

The **stable rank** of a matrix $A$ is

$$\mathrm{sr}(A) = \frac{\lVert A \rVert_{\mathrm{F}}^2}{\lVert A \rVert^2},$$

the squared Frobenius norm over the squared operator norm. For a matrix with singular values $s_1 \ge \dots \ge s_r > 0$ it equals $(\sum_i s_i^2) / s_1^2$: it is at least $1$ and at most $r$, the rank, and it reaches $1$ exactly when one direction carries all the energy and $r$ when the nonzero singular values are all equal. It is the ratio of the total energy to the largest single-direction share of it.

> [!notation]
> - $A$ — the matrix whose stable rank is defined.
> - $s_i$ — the $i$-th largest singular value of $A$.
> - $r$ — the rank of $A$.
> - $\mathrm{sr}$ — the stable rank.
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

```quote
We use $\sr(\bm{A}):=\|\bm{A}\|_{F}^{2}/\|\bm{A}\|^{2}$ to denote the stable rank of $\bm{A}$. The stable rank quantifies the effective dimensionality, which captures the isotropy of the row vectors.
```

## Remarks

- The source writes the stable rank as `\sr`; the wiki's [[Effective rank of a matrix (definition)|effective rank]] is a different measure of the same spread, the spectral entropy of the normalized singular values.
- In a [[Spectral in-context classification task]], the stable rank of the class-center spectrum is the control the source varies: the training assumption 2.2 asks for the stable rank of the training spectrum to be of order $K$, and the generalization bounds of [[yoon2026transformers]] tighten as the stable rank of the test spectrum grows.