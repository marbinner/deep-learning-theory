---
type: assumption
summary: "The derivative of the loss in the projections of the input grows at most linearly and has bounded first and second derivatives, and so does the gradient of a separable penalty."
axis: objective
source: "[[fan2026highdimensional]]"
locator: "Assumption 2.3"
review: draft
---

The gradient of the loss on one example with respect to the projections of the input on the weights is a function of these projections, of the projections on the target directions and of the label noise. This function grows at most linearly in all its arguments, and its first and second derivatives are bounded. The penalty is a sum over the input coordinates, and its gradient meets the same bounds.

```quote
Furthermore, $f$ and $g$ are twice continuously-differentiable, with all first and second order partial derivatives uniformly bounded by $C$.
These conditions hold, for example, with sufficiently smooth and Lipschitz activation $\sigma(\cdot)$, smooth and pseudo-Lipschitz loss $L(\cdot,\cdot)$
```

## Remarks

- The source names smooth Lipschitz activations with a smooth loss, and the ridge penalty, as examples. For the squared loss with an activation that is not linear, the derivative of the gradient contains the label times the second derivative of the activation. A uniform bound on it then also needs bounded labels, which the source does not say. A link that grows quadratically, such as the square in phase retrieval, does not meet the condition with the squared loss.
