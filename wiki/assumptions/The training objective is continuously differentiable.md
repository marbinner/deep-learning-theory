---
type: assumption
aliases: [Continuously differentiable objective]
summary: The training objective has a continuous first derivative, so its gradient exists at every point of the parameter space.
axis: objective
source: "[[bottou2018optimization]]"
locator: "Section 6"
review: draft
---

The training objective $\mathcal{L}$ is **continuously differentiable** on the parameter space: its gradient $\nabla_\theta \mathcal{L}(\theta)$ exists at every point and is a continuous function of the parameters.

```quote
Consider, for example, the full gradient iteration for minimizing a continuously differentiable function $F:\mathbb{R}^{d}\to\mathbb{R}$, namely

$$w_{k+1}\leftarrow w_{k}-\alpha_{k}\nabla F(w_{k}).$$

(6.1)
```

## Remarks

- The source writes the objective `F` and the parameters `w`; this note writes $\mathcal{L}$ and $\theta$, as the wiki's [[Notation]] does.
- The condition is weaker than [[The training objective is twice continuously differentiable]]: a twice continuously differentiable objective has a continuous gradient, but a continuously differentiable one need not have a Hessian at every point.
