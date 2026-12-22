---
type: assumption
summary: Each trained attention matrix is the product of two factors that are trained separately, one for the queries and one for the keys.
axis: architecture
source: "[[xu2026highdimensional]]"
locator: "Section 4.1"
review: draft
---

Every attention matrix has the form $A_k=U_kV_k^\top$ with two factors $U_k,V_k\in\mathbb R^{d\times m_k}$, and training moves both. The widths $m_k$ grow at most like a fixed power of $d$.

```quote
For each index $k=1,\ldots,K$, let $U_{k},V_{k}\in\mathbb{R}^{d\times d_{k}}$ and define the associated matrices $M_{k}:=U_{k}V_{k}^{\top}$, $A_{k}:=U_{k}U_{k}^{\top}$ and $B_{k}:=V_{k}V_{k}^{\top}$.
```

> [!notation]
> - $A_k$ — the $k$-th attention matrix, in $\mathbb R^{d\times d}$. The source writes it `M_k` and uses `A_k` for the Gram matrix of the first factor.
> - $U_k$ — the first factor of the $k$-th attention matrix.
> - $V_k$ — the second factor of the $k$-th attention matrix.

## Remarks

- The matrix need not be symmetric or positive semi-definite, which is the difference from a [[Tied attention matrix]].
- The mean of a score, $\frac{1}{\sqrt d}\operatorname{tr}A_k$ times the covariance of the two tokens, can now stay bounded, so it is not subtracted.
