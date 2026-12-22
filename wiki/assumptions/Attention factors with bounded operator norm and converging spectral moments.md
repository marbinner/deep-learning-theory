---
type: assumption
summary: At initialization the factors of the attention matrices have a bounded operator norm and a Frobenius norm of order sqrt(d), and all normalized traces of products of the matrices converge.
axis: initialization
source: "[[xu2026highdimensional]]"
locator: "Assumption 2, items 2 and 3"
review: draft
---

At initialization every factor $W_k$ of an attention matrix has $\lVert W_k\rVert_{\mathrm F}\asymp\sqrt d$ and an operator norm below a constant that does not depend on the token dimension $d$. For every product of $j$ attention matrices, with repetitions allowed, the normalized trace $\frac1d\operatorname{tr}[A_{k_1}A_{k_2}\cdots A_{k_j}]$ converges in probability as $d\to\infty$. The fixed matrices of the target are included.

```quote
At initialization, the weights $W_{k}^{(0)}$ satisfy $\|W_{k}^{(0)}\|_{F}=\Theta(\sqrt{d})$. Additionally, there exists a constant $C_{0}>0$ independent of $d$ such that $\sup_{1\leq k\leq K}\|W_{k}^{(0)}\|_{\text{op}}\leq C_{0}$ almost surely.
```

> [!notation]
> - $A_k$ — the $k$-th attention matrix.
> - $\lVert\cdot\rVert_{\mathrm F}$ — the Frobenius norm.

## Remarks

- The typical spectrum of a weight matrix at initialization meets the condition; a matrix with a fixed number of eigenvalues that grow with $d$ does not.
