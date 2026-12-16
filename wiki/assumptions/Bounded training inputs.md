---
type: assumption
summary: The Euclidean norm of every training input is bounded by a constant rho at least one.
axis: data
source: "[[jacot2024wide]]"
locator: "Theorem 4.4"
review: draft
---

There is a constant $\rho \ge 1$ such that every training input has Euclidean norm at most $\rho$:

$$\lVert x_i\rVert \le \rho \qquad \text{for every } i = 1, \dots, n .$$

```quote
Fix $0<\epsilon_{1}\leq\frac{1}{2}\sqrt{\frac{(K-1)N}{K}}$, $\epsilon_{2}>0$, let $b\geq 1$ be s.t. $\|X_{:i}\|_{2}\leq b$ for all $i$, and run $k$ steps of $\lambda$-regularized GD with step size $\eta$, where
```

> [!notation]
> - $\rho$ — the bound on the Euclidean norm of the training inputs.

## Remarks

- The source writes the training data as $X$ and its $i$-th column as `X_{:i}`; this note writes the $i$-th training input as $x_i$ in the wiki's notation.
- The condition says nothing about the distribution of the inputs, only that their norms are finite and bounded.
