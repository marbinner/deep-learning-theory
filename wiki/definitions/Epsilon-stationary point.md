---
type: definition
kind: property
aliases: ["epsilon-stationary point", "Approximate stationary point"]
summary: A parameter vector whose gradient has norm at most the tolerance epsilon, so the objective is nearly stationary there.
axis: objective
source: "[[carmon2020lower]]"
locator: "Section 1, Eq. (1)"
review: draft
---

A parameter vector $\theta \in \mathbb{R}^p$ is an **$\varepsilon$-stationary point** of the training objective $\mathcal{L}$ when the norm of its gradient is at most the tolerance $\varepsilon > 0$:

$$\lVert \nabla_\theta \mathcal{L}(\theta) \rVert \le \varepsilon .$$

Every [[Critical point|critical point]] is an $\varepsilon$-stationary point for every $\varepsilon > 0$, since its gradient vanishes, and an $\varepsilon$-stationary point need not be critical or near a local minimum.

```quote
In general, it is intractable to even approximately
minimize such $f$ [35, 33], so—following an
established line of research—we consider the problem of
finding an $\epsilon$-stationary point of $f$,
meaning some $x\in\mathbb{R}^{d}$ such that

$$\left\|{\nabla f(x)}\right\|\leq\epsilon.$$
```

> [!notation]
> - $\varepsilon$ — the target accuracy: the upper bound on the norm of the gradient at an approximate stationary point.

## Remarks

- The source writes the parameter `x`, the objective `f` and the accuracy `\epsilon`; the wiki writes $\theta$, $\mathcal{L}$ and $\varepsilon$.
- The definition is a condition on a single point, not on the whole run and not on the loss value. A point with small gradient can be a saddle or a local maximum, and it can have loss far above the smallest value of $\mathcal{L}$.
- The lower bounds on [[Lower bounds for nonconvex optimization]] bound the number of queries needed to reach a point satisfying this inequality, not the number needed to reach a global minimum.
