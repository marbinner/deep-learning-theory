---
type: assumption
summary: The matrix to be recovered is symmetric positive semidefinite of rank at most the number of columns of the factor.
axis: target
source: "[[bhojanapalli2016global]]"
locator: "Section 1, footnote 1, and problem (1)"
uses: ["[[Matrix factorization regression]]"]
review: draft
---

The target of [[Matrix factorization regression|matrix sensing]] is a symmetric positive semidefinite matrix $Z^\star \in \mathbb{R}^{D \times D}$ whose rank is at most $r$, the number of columns of the factor $U$. So there is a factor $U^\star \in \mathbb{R}^{D \times r}$ with

$$Z^\star = U^\star U^{\star\top} .$$

```quote
We study the case where $\bm{X^{*}}$ is PSD. We believe the techniques developed here can be used to extend results to the general case. [...] Even if we know that $\operatorname{rank}(\bm{X^{*}})\leq r$, having many measurements might not be sufficient for recovery if they are not “spread out” enough.
```

> [!notation]
> - $U^\star$ — a factor of the target, with $Z^\star = U^\star U^{\star\top}$.

## Remarks

- The source writes the target as `X^*` and its factor as `U^*`; this note writes $Z^\star$ and $U^\star$, following the letters $Z$ and $U$ of [[Matrix factorization (definition)]].
- The rank condition is not a constraint that the algorithm enforces: the factor has $r$ columns, so the fitted matrix $U U^\top$ has rank at most $r$ whatever $U$ is.
- The source states the positive semidefinite case as its setting and says that the techniques may extend to the general case; the theorems of the page are for the positive semidefinite case.
