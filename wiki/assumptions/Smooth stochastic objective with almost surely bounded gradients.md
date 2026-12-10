---
type: assumption
summary: The training objective is smooth and bounded below and every stochastic gradient is almost surely bounded in sup norm.
axis: objective
source: "[[defossez2020simple]]"
locator: "Section 2.3"
review: draft
---

The three conditions of the source, one on the objective and two on its stochastic gradients. The objective $\mathcal{L}$ is bounded below,

$$\mathcal{L}(\theta) \ge \mathcal{L}_\star \qquad \text{for all } \theta,$$

its gradient is Lipschitz with respect to the Euclidean norm,

$$\lVert \nabla_\theta \mathcal{L}(\theta) - \nabla_\theta \mathcal{L}(\theta') \rVert \le U \, \lVert \theta - \theta' \rVert \qquad \text{for all } \theta, \theta',$$

and there is $G \ge \sqrt{\xi}$ such that every stochastic gradient of the loss at every parameter value satisfies

$$\lVert \nabla f(\theta) \rVert_\infty \le G - \sqrt{\xi} \qquad \text{a.s.},$$

with $\xi$ the constant in the denominator of [[Adam]]. The sup-norm bound is almost sure and uniform in the parameters; the source discusses it as a strong assumption that holds, for instance, for logistic regression without weight penalty on bounded inputs.

> [!notation]
> - $U$ — the upper bound on the curvature of the objective: the constant of the Lipschitz gradient, equal to the largest magnitude of an eigenvalue of its Hessian.
> - $G$ — the almost sure bound on the sup norm of the stochastic gradients, less $\sqrt{\xi}$ in the source's statement.

```quote
We make three assumptions. We first assume $F$ is bounded below by $F_{*}$, that is, [...] We then assume the $\ell_{\infty}$ norm of the stochastic gradients is uniformly almost surely bounded, i.e. there is $R\geq\sqrt{\epsilon}$ ($\sqrt{\epsilon}$ is used here to simplify the final bounds) so that [...] and finally, the smoothness of the objective function, e.g., its gradient is $L$-Liptchitz-continuous with respect to the $\ell_{2}$-norm: [...] We discuss the use of assumption (7) in Section 4.2.
```

## Remarks

- The source writes the objective `F`, its smallest value `F_{*}`, the smoothness constant `L` and the stability constant `\epsilon`; the wiki writes $\mathcal{L}$, $\mathcal{L}_\star$, $U$ and $\xi$, and declares $R$ here. $L$ is the depth of a network in this wiki, so the smoothness constant takes the letter the wiki gives it on [[Lipschitz gradient of the training objective]].
- The two conditions of the objective are [[Lipschitz gradient of the training objective]] and [[Objective bounded below by its smallest value]]; the sup-norm bound on the stochastic gradients is the new part, and it is a condition on the noise, not on the loss. The source notes that a bound on the expected gradient alone gives a bound on the $4/3$ moment of the gradient norm raised to the power $2/3$, instead of the bound on its second moment that the theorem states, and that an affine growth condition on the noise is the weaker form used elsewhere.
- A bound on $\lVert \nabla f \rVert_\infty$ bounds every coordinate, so it rules out gradients with a few very large coordinates; the source's bound is what its theorems use, and its bounds grow with the dimension $d$ through it.