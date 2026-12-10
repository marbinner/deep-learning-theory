---
type: assumption
summary: The linear potential and the interaction kernel of the mean-field risk are differentiable in the parameter of a neuron, with a bounded gradient.
axis: objective
source: "[[mei2018mean]]"
locator: "Proposition 2"
review: draft
---

The linear potential $V$ and the interaction kernel $U$ of the [[The mean-field risk is convex in the distribution of neurons|mean-field risk]] are differentiable as functions of the parameter $\theta$ of a neuron, and their gradients are bounded on the parameter space. The condition is on the risk as a function of the parameter, not on the data: it asks that the risk vary smoothly when a neuron moves.

```quote
Assume $V(\,\cdot\,),U(\,\cdot\,,\,\cdot\,)$ to be differentiable with bounded gradient. If $\rho_{t}$ is a solution of the PDE (7), then $R(\rho_{t})$ is non-increasing.
```

## Remarks

- The source uses the condition to read the fixed points of the distributional dynamics off the gradient of the potential ([[mei2018mean]], Proposition 2). It is the smoothness that lets the flow be written as a continuity equation with a velocity field.
- The corresponding condition of [[chizat2018global]] is on the loss as a function on the Hilbert space of predictors, where this one is on the potentials as functions of a neuron's parameter: the source asks that the loss be convex and differentiable with a differential that is Lipschitz on bounded sets (Assumptions 3.2 and 3.4).
