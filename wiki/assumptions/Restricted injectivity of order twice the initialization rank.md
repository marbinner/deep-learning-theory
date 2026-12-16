---
type: assumption
summary: The measurement operator is injective on positive semidefinite matrices of rank at most twice the initialization rank.
axis: data
source: "[[eftekhari2020limitations]]"
locator: "Assumption 3.1(iii)"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The measurement operator $\mathcal{A}$ of [[Matrix factorization regression|matrix sensing]] satisfies the $(2\operatorname{rank}(U_0))$-restricted injectivity property: for every positive semidefinite matrix $X$ of rank at most $2\operatorname{rank}(U_0)$,

$$\mathcal{A}(X) = 0 \implies X = 0 .$$

Let

$$\alpha := \min\{ \lVert \mathcal{A}(X) \rVert : \lVert X \rVert_{\mathrm{F}} = 1,\; \operatorname{rank}(X) \le 2\operatorname{rank}(U_0) \}$$

be the corresponding isometry constant.

```quote
- (iii)

(Restricted injectivity). Assume that the linear operator $\mathcal{A}$ in (sense) satisfies the $(2\mathrm{rank}(U_{0}))$-restricted injectivity property, abbreviated as $(2\mathrm{rank}(U_{0}))$-RIP. More specifically, we assume that $\mathcal{A}(X)=0\Longrightarrow X=0$,
for every PSD matrix $X$ with $\mathrm{rank}(X)\leq 2\mathrm{rank}(U_{0})$. We let $\alpha$ denote the corresponding isometry constant, i.e., $\alpha:=\min\{\|\mathcal{A}(X)\|_{\mathrm{F}}:\|X\|_{\mathrm{F}}=1,\,\mathrm{rank}(X)\leq 2\mathrm{rank}(U_{0})\}$.
```

> [!notation]
> - $U_0$ — the initial factor of the gradient flow.
> - $\alpha$ — the isometry constant: the smallest measurement norm of a rank-$2\operatorname{rank}(U_0)$ positive semidefinite matrix of unit Frobenius norm.
> - $\mathrm{F}$ — the label of the Frobenius norm.

## Remarks

- The source writes the vector norm of $\mathcal{A}(X)$ as `\|\mathcal{A}(X)\|_{\mathrm{F}}`; this note writes $\lVert \mathcal{A}(X) \rVert$, the Euclidean norm of the measurement vector, which is the same quantity.
- Unlike [[Restricted isometry property of the measurement operator]], this condition is one-sided injectivity on positive semidefinite matrices and has no upper bound on $\lVert \mathcal{A}(X) \rVert$; its order depends on the rank of the initialization, not on the target rank.
- The source says a generic Gaussian operator satisfies this property with overwhelming probability once $k = \Omega(\operatorname{rank}(U_0) D \log D)$, so a limited measurement budget forces a low-rank initialization ([[eftekhari2020limitations]], Remark 3.6).
