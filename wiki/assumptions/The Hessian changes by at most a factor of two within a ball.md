---
type: assumption
summary: Within a ball of radius r, the Hessian of the training objective changes by at most a factor of two, in the sense that the norm of the product of one Hessian's inverse with the other's is at most two.
axis: objective
source: "[[liu2024sophia]]"
locator: "Assumption 4.2, Equation (15)"
review: draft
---

There is a constant $r > 0$ such that for every pair of parameters whose distance is at most $r$,

$$\lVert H(\theta')^{-1} H(\theta) \rVert \le 2 ,$$

where $H(\theta)$ is the Hessian of the training objective at $\theta$ and $\lVert \cdot \rVert$ is the operator norm. The condition says that within a ball of radius $r$ the Hessian does not change by more than a factor of two; the source states it this way, with the inverse of one Hessian times the other.

```quote
The following assumptions state that the Hessian has a certain form of continuity—within a neighborhood of size $R$, the ratio between the Hessians, $\nabla^{2}L(\theta^{\prime})^{-1}\nabla^{2}L(\theta)$, is assumed to be bounded by a constant 2.

$\displaystyle\forall\theta,\theta^{\prime}\in\mathbb{R}^{d},\left\|\theta-\theta^{\prime}\right\|_{2}\leq R\implies\left\|\nabla^{2}L(\theta^{\prime})^{-1}\nabla^{2}L(\theta)\right\|_{2}\leq 2$
```

> [!notation]
> - $r$ — the radius of the ball within which the Hessian of the training objective changes by at most a factor of two; the source writes it as `R`.

## Remarks

- The source writes the objective as `L`, its Hessian as `\nabla^{2}L` and its radius as `R`; the wiki writes $\mathcal{L}$, $H$ and $r$, because $R$ is the risk in the wiki's notation. The norm in the displayed formula of the source is the operator norm; the norm on the distance $\lVert \theta - \theta' \rVert_2$ is the Euclidean one.
- The source does not state that the Hessians are invertible. Its Assumption 4.1 gives a twice continuously differentiable strictly convex loss with a minimizer, and its Assumption 4.2 writes the ratio of the Hessians as the condition; in the source's proof the Hessians are positive definite on the region the two assumptions cover, which its proof of Lemma D.7 derives from the two assumptions together.
- It is a continuity condition on the Hessian, not a bound on its size: it does not say the Hessian is small, only that it does not change fast within a ball of radius $r$.
- Together with [[The training objective is strictly convex with a unique minimizer]] it is the whole standing assumption of the condition-number-free runtime bound of [[liu2024sophia]], Theorem 4.3, whose clip threshold is set to $r / (2\sqrt{d})$.
