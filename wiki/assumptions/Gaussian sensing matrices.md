---
type: assumption
summary: The sensing matrices of a matrix sensing instance have independent standard Gaussian entries.
axis: data
source: "[[stephanovitch2026label]]"
locator: "Section 2.1, Measurements"
review: draft
---

In [[Matrix sensing (definition)|matrix sensing]], the measurement matrices $A_1, \dots, A_n \in \mathbb{R}^{d_1 \times d_2}$ have independent standard Gaussian entries, so the measurements are $y_i = \langle A_i, M_\star \rangle$ for a fixed target $M_\star$, and the sensing map $[\mathcal{A}(M)]_i = \langle A_i, M \rangle$ has rows that are independent standard Gaussian matrices.

```quote
Let $M_{\star}\in\mathbb{R}^{d_{1}\times d_{2}}$ be a fixed nonzero matrix of rank $r$. We observe

$$y_{i}=\left\langle A_{i},M_{\star}\right\rangle,\qquad i=1,\ldots,n,$$

where $A_{i}\in\mathbb{R}^{d_{1}\times d_{2}}$ has independent standard Gaussian entries. Define the sensing map

$$\mathcal{A}:\mathbb{R}^{d_{1}\times d_{2}}\to\mathbb{R}^{n},\qquad[\mathcal{A}(M)]_{i}=\left\langle A_{i},M\right\rangle.$$
```

> [!notation]
> - $M$ — the matrix being measured, of the same size as the target; $A_i$ — the $i$-th sensing matrix.
> - $\mathcal{A}$ — the sensing map, whose $i$-th component is the inner product with $A_i$.

## Remarks

- The high-probability events of [[stephanovitch2026label]] — the restricted-isometry-type bounds and the uniqueness of the target as the minimizer of the weighted nuclear norm — are assembled over this Gaussian ensemble; the deterministic half of the separation theorem holds for any sensing instance with full row rank, and only the Gaussian half of [[Gradient descent on a large-initialized matrix factorization selects the linearized interpolator]] and the recovery of [[Label-noise SGD recovers a low-rank matrix that gradient descent does not]] rely on it.