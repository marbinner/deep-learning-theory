---
type: assumption
summary: At initialization the query factor and the key factor of every trained attention matrix have bounded operator norms and converging moments, and their Gram matrices have normalized traces that are positive and differ by at least a constant.
axis: initialization
source: "[[xu2026highdimensional]]"
locator: "Assumption 4, items 2 to 4"
review: draft
---

For an [[Untied attention matrix|untied attention matrix]] $A_k=U_kV_k^\top$, the operator norms of $U_k$ and $V_k$ at initialization stay below a constant that does not depend on the token dimension $d$, and all normalized traces of products of the matrices $A_k$, $A_k^\top$, $U_kU_k^\top$ and $V_kV_k^\top$ converge. For every trained $k$, the limits of $\frac1d\lVert U_k\rVert_{\mathrm F}^2$ and $\frac1d\lVert V_k\rVert_{\mathrm F}^2$ are positive and differ by at least a constant.

```quote
Assumption 4.4 is a technical non-degeneracy condition used to control the denominator $t_{k}^{A}+t_{k}^{B}$ of (30) and obtain uniform bounds along the slow trajectory. It is satisfied, for example, by independent Gaussian initializations with slightly different variances for $U_{k}$ and $V_{k}$.
```

> [!notation]
> - $A_k$ — the $k$-th attention matrix.
> - $U_k$ — the first factor of the $k$-th attention matrix.
> - $V_k$ — the second factor of the $k$-th attention matrix.
> - $\lVert\cdot\rVert_{\mathrm F}$ — the Frobenius norm.

## Remarks

- Factors drawn with the same variance do not meet the condition. The source calls it technical.
