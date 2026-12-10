---
type: assumption
aliases: [Cubic-regularized objective with a unique minimizer]
summary: The objective is the cubic-regularized problem, a quadratic plus a cubic regularizer, and it has a unique minimizer.
axis: objective
source: "[[wang2021quickly]]"
locator: "Section 4.1"
review: draft
---

The objective is the cubic-regularized problem,

$$\mathcal{L}(\theta) = \tfrac{1}{2} \theta^\top A \theta + v^\top \theta + \tfrac{\mu}{3} \lVert \theta \rVert^3,$$

with $A$ a symmetric, possibly indefinite matrix, $v$ a vector and $\mu > 0$ the coefficient of the cubic regularizer. The problem has a unique minimizer $\theta_\star$, which the source takes as an assumption: it holds when $\mu \lVert \theta_\star \rVert > \gamma$, where $\gamma$ is the negative of the smallest eigenvalue of $A$.

```quote
Denote $w_{*}$ as a global minimizer of the cubic-regularized problem (2) [...] Furthermore, the minimizer $w_{*}$ is unique if $\rho\|w_{*}\|>\gamma$. In this paper, we assume that the problem has a unique minimizer so that $\rho\|w_{*}\|>\gamma$.
```

> [!notation]
> - $A$ — the symmetric, possibly indefinite matrix of the quadratic term of the objective.
> - $v$ — the vector of the linear term of the objective. The source writes `b`; the wiki reserves `b` for a bias, so this note writes `v`.
> - $\mu$ — the coefficient of the cubic regularizer. The source writes `\rho`; the wiki writes $\rho$ for the momentum parameter of [[Stochastic gradient descent with momentum]], so this note writes $\mu$.
> - $\theta_\star$ — the unique minimizer of the objective. The source writes `w_\star`.
> - $\gamma$ — the negative of the smallest eigenvalue of $A$, written `-lambda^(1)(A)` in the source; $\gamma_+$ is its positive part. The smallest eigenvalue may be negative.

## Remarks

- The unique minimizer is what makes the benign region a neighbourhood of one point around which the objective is one-point strongly convex; without it the result has no single point to enter.
- [[Heavy ball momentum enters the benign region of the cubic-regularized problem faster than gradient descent]] holds under it.
