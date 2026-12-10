---
type: definition
kind: object
summary: A quadratic penalty on the parameters added to the training objective, whose gradient grows with the parameters.
axis: objective
source: "[[loshchilov2019decoupled]]"
locator: "Section 2, Proposition 1"
review: draft
---

**L2 regularization** adds to the training objective a quadratic penalty on the parameters. With $\theta$ the parameters and $\lambda \ge 0$ the strength of the penalty,

$$\mathcal{L}_\lambda(\theta) = \mathcal{L}(\theta) + \frac{\lambda}{2}\lVert\theta\rVert^2 ,$$

where $\mathcal{L}(\theta)$ is the average loss on the training sample. The gradient of the penalty is $\lambda\theta$, so a step on the penalized objective carries a pull towards the origin that grows with the norm of the parameters.

```quote
Standard SGD with base learning rate $\alpha$ executes the same steps on batch loss functions $f_{t}(\bm{\theta})$ with weight decay $\lambda$ (defined in Equation 1) as it executes without weight decay on $f_{t}^{\text{reg}}(\bm{\theta})=f_{t}(\bm{\theta})+\frac{\lambda^{\prime}}{2}\left\lVert\bm{\theta}\right\rVert_{2}^{2}$, with $\lambda^{\prime}=\frac{\lambda}{\alpha}$.
```

## Remarks

- The source writes the coefficient of the penalty as `λ′` and the learning rate as `α`; this note writes the coefficient $\lambda$ and includes the penalty in the objective that a result states, so that a result about an L2-regularized objective names this note as its condition on the objective, and its statement carries no second coefficient for the same thing.
- The penalty is part of the objective, not of the update: it enters the gradient, so an optimizer that rescales the gradient rescales the penalty along with it. That is what separates it from [[Weight decay (definition)|weight decay]], which is applied to the parameters directly.
- [[Ridge penalty on the weights]] is the same kind of condition, stated for one model with a particular scaling of the weights.
