---
type: definition
kind: quantity
summary: The curvature of the training objective along one unit direction of parameter space, the second derivative of the loss in that direction.
source: "[[pan2023toward]]"
locator: "Section 3.1"
review: draft
---

The **directional sharpness** of the training objective $\mathcal{L}$ at the parameters $\theta$ in the unit direction $v$, with $\lVert v \rVert = 1$, is

$$v^\top \nabla_\theta^2 \mathcal{L}(\theta) \, v ,$$

the second derivative of the loss along the line through $\theta$ in the direction $v$. For an update step of length $\eta$, the second-order term of the Taylor expansion of the loss is $\tfrac{1}{2} \eta^2$ times the directional sharpness in the direction of the step, so that a large directional sharpness bounds the step that can be taken before the loss rises.

```quote
Motivated by the definition of sharpness and the above observations, we define the directional sharpness of a function $f$ at $x$ in the direction $v\in\mathbb{R}^{d},\|v\|_{2}=1$ as $v^{\top}\nabla^{2}f(x)v$.
```

> [!notation]
> - $v$ — a direction in parameter space, a vector of unit length.

## Remarks

- The source writes the objective as `f`, the parameters as `x` and the direction as `v`; this note writes $\mathcal{L}$ and $\theta$, as the [[Notation]] does.
- Directional sharpness is not the [[Sharpness (definition)|sharpness]]: the sharpness is the largest eigenvalue of the Hessian, which is the worst direction, while the directional sharpness is the curvature along the one direction an algorithm actually takes.
- The source calls the first-order term of the same expansion the gradient correlation, the inner product of the gradient with the update step; this note defines only the second-order term.