---
type: assumption
summary: Every few columns of the design matrix are close to an orthonormal system, with a constant below the square root of two minus one.
axis: data
source: "[[pesme2023saddle]]"
locator: "Section 3.3"
review: draft
---

The design matrix satisfies the **restricted isometry property** of order $2r$ with a constant $\varepsilon < \sqrt{2} - 1$: for every set of at most $2r$ columns, the matrix of their inner products divided by $n$ has all its eigenvalues in the interval $[1 - \varepsilon, 1 + \varepsilon]$.

```quote
Furthermore we assume that the feature matrix $X\in\mathbb{R}^{n,d}$ satisfies the $2r$-restricted isometry property with constant $\tilde{\varepsilon}<\sqrt{2}-1<1/2$: i.e. for all submatrix $X_{s}$ where we extract any $s\leq 2r$ columns of $X$, the matrix $X_{s}^{\top}X_{s}/n$ of size $s\times s$ has all its eigenvalues in the interval $[1-\tilde{\varepsilon},1+\tilde{\varepsilon}]$.
```

> [!notation]
> - $r$ — the number of nonzero coordinates of the target.
> - $\varepsilon$ — the constant of the restricted isometry property.

## Remarks

- The source writes the constant as `\tilde{\varepsilon}`. The wiki writes $\varepsilon$, and the statement that uses the condition uses the same letter.
- The condition is on the design matrix alone. The source takes it together with a gap condition on the target, which is a condition on the target and a note of its own.
- A constant below $\sqrt{2} - 1$ is what the compressed sensing literature needs for the sparsest solution of the regression problem to be the target itself ([[pesme2023saddle]], Section 3.3).
