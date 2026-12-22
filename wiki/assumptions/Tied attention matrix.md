---
type: assumption
summary: Each trained attention matrix is the product of one factor with its own transpose, so it is symmetric and positive semi-definite, and the scores enter the loss with their mean subtracted.
axis: architecture
source: "[[xu2026highdimensional]]"
locator: "Section 3.1"
review: draft
---

Every attention matrix has the form $A_k=W_kW_k^\top$ with a factor $W_k\in\mathbb R^{d\times m_k}$, and training moves the factor. So queries and keys use the same map. The widths $m_k$ grow at most like a fixed power of $d$. The trace of $A_k$ is of order $d$, so the scores are taken with their mean subtracted:

$$\bar g_{ss'k}=\frac{1}{\sqrt d}\operatorname{tr}\left[A_k\left(z_{s'}z_s^\top-C_{ss'}I_d\right)\right].$$

```quote
For tied attention, the trace of $S_{k}=W_{k}W_{k}^{\top}$ is typically of order $d$. The pre-activation $d^{-1/2}x_{i}^{\top}S_{k}x_{j}$ therefore contains a diverging contribution. Following the centered formulation of Appendix C.2, we consider the regularized loss
```

> [!notation]
> - $A_k$ — the $k$-th attention matrix, in $\mathbb R^{d\times d}$.
> - $z_s$ — the token at position $s$, a vector in $\mathbb R^d$.
> - $s$ — a position in the sequence.
> - $C$ — the covariance matrix between positions.
> - $\bar g$ — the array of the centred scores.

## Remarks

- Two matrices that are both tied and both have a positive trace have a positive overlap even if they know nothing of each other. Statements about learning therefore subtract the trace first.
- The other parameterizations of the source are a product of two different factors ([[Untied attention matrix]]), and the matrix $A_k$ trained directly.
