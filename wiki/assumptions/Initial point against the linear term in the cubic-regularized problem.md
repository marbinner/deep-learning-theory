---
type: assumption
aliases: [Initial point aligned against the linear term]
summary: The initial point of the cubic-regularized problem has a non-positive projection on the eigenvector of the smallest eigenvalue of A, against the linear term on that eigenvector.
axis: initialization
source: "[[wang2021quickly]]"
locator: "Theorem 2"
review: draft
---

Let $A$ be the symmetric, possibly indefinite matrix of the quadratic term of the cubic-regularized problem, and $v$ the vector of its linear term. Write $\theta_0^{(1)}$ and $v^{(1)}$ for the coordinates of the initial point $\theta_0$ and of $v$ on the eigenvector of the smallest eigenvalue of $A$. The initial point satisfies $\theta_0^{(1)} v^{(1)} \le 0$. The source notes this can be met by taking the initial point to be a negative multiple of $v / \lVert v \rVert$.

```quote
Suppose that the initialization satisfies $w_{0}^{(1)}b^{(1)}\leq 0$. [...] Lastly, the condition $w_{0}^{(1)}b^{(1)}\leq 0$ in Theorem 2 can be satisfied by $w_{0}=w_{-1}=-r\frac{b}{\|b\|}$ for any $r>0$.
```

> [!notation]
> - $A$ — the symmetric, possibly indefinite matrix of the quadratic term of the objective.
> - $v$ — the vector of the linear term of the objective. The source writes `b`; the wiki reserves `b` for a bias, so this note writes `v`.

## Remarks

- The condition restricts only the initial point, on the one coordinate that drives the growth of the iterate toward the benign region; the source states it as a hypothesis of Theorem 2.
- [[Heavy ball momentum enters the benign region of the cubic-regularized problem faster than gradient descent]] holds under it.
