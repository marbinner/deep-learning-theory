---
type: assumption
aliases: [Residuals of controlled size]
summary: The training residuals are at most of order the square root of the sample size in total norm and at most polynomially small in the largest entry, with probability tending to one.
axis: target
source: "[[young2026onestep]]"
locator: "Assumption 3"
models: ["[[Two-layer network]]"]
review: draft
---

With probability $1 - o(1)$ as the sample size $n$ grows, the vector $r$ of the training residuals at initialization — the negatives of the derivatives of the loss at the initial parameters — satisfies

$$\lVert r \rVert_2 \le n^{1/2 + o(1)}, \qquad \lVert r \rVert_\infty \le n^{o(1)}.$$

The residuals are not too large in total and are not dominated by a few entries. For the squared loss the residual of example $i$ is $y_i - f(x_i)$ at initialization.

```quote
We assume that the training residuals have controlled $\ell_{2}$ norm and do not concentrate on a few entries. [...] With probability $1-o(1)$, $$\|r_{\mathrm{tr}}\|_{2}\leq n^{1/2+o(1)},\qquad\|r_{\mathrm{tr}}\|_{\infty}\leq n^{o(1)}.$$ We note that Assumption 3 is a mild condition, and holds, for example, when the residuals $r_{a}$ are uniformly sub-Gaussian
```

> [!notation]
> - $r$ — the vector of the training residuals at initialization, $r_i$ the residual of example $i$; the source writes it `r_tr`.

## Remarks

- The source states this as Assumption 3 of [[young2026onestep]]. Theorem 5 assumes it, among Assumptions 1–4; Proposition 7 and Corollary 9 do not, and for Proposition 7's example the source derives the bound inside its proof from the squared loss with labels equal to the spike coordinate. The condition is mild, the source says, and holds for example when the residuals are uniformly sub-Gaussian.
- The labels and the loss enter the source's theorems only through this bound: no target model, single-index or otherwise, is assumed.
- The source writes the residual vector as `r_tr`; this wiki writes $r$.