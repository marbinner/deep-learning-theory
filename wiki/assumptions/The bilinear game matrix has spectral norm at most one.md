---
type: assumption
summary: The matrix A of the bilinear zero-sum game min_s max_r s^T A r has operator norm at most one.
axis: objective
source: "[[daskalakis2018training]]"
locator: "Section 4, before Theorem 1"
review: draft
---

In the bilinear game $\min_s\max_r s^\top A r$, the matrix $A$ satisfies

$$\lVert A\rVert = \lambda_\infty \le 1,$$

where $\lVert A\rVert$ is the spectral norm. The source notes that this is no restriction on the set of equilibria, because scaling $A$ by a positive constant does not change its min-max solutions and only scales the optimal value by that constant.

```quote
We will analyze Optimistic Mirror Descent under the assumption $\lambda_{\infty}\leq 1$, where $\lambda_{\infty}=\max\{||A||,||A^{T}||\}$ and $||\cdot||$ denotes spectral norm of matrices. We can always enforce that $\lambda_{\infty}\leq 1$ by appropriately scaling $A$. Scaling $A$ by some positive factor clearly does not change the min-max solutions $(x^{*},y^{*})$, only scales the optimal value $x^{*T}Ay^{*}$ by the same factor.
```

> [!notation]
> - $A$ — the matrix of the bilinear game.
> - $s$ — the minimizing player's parameter vector; the source writes it `x`.
> - $r$ — the maximizing player's parameter vector; the source writes it `y`.
> - $\lambda_\infty$ — the maximum of the spectral norms of $A$ and $A^\top$; for the norms used here both equal $\lVert A\rVert$.

## Remarks

- The source writes the players' vectors as `x` and `y` and their equilibrium pair as `(x^*,y^*)`; this note writes $s$ and $r$, as in [[Optimistic mirror descent]].
- The theorem also assumes a small constant step size and an initialization in the column spaces of the matrix; those are the assumptions [[Small constant learning rate]] and [[Optimistic mirror descent is initialized in the ranges of the game matrix]].
