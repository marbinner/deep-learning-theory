---
type: assumption
summary: The step size lies below the bound where the gradient of the loss is analytic and bounded on a ball around the initialization, the regime where the modified equation approximates gradient descent.
axis: regime
source: "[[barrett2021implicit]]"
locator: "Remark 3.2"
review: draft
---

The step size $\eta$ of gradient descent lies below the bound `h_0 = CR/M` that the source names, where the gradient of the training objective is analytic and bounded by `M` on a ball of radius `R` around the initialization point, and `C` depends on the numerical method only. The source calls this the moderate learning rate regime: below it the gradient flow of the modified loss approximates the steps of gradient descent.

```quote
A direct application of a standard result in backward error analysis (Hairer & Lubich (1997), Thm. 1) indicates that the learning rate range where the gradient flow of the modified loss provides a good approximation of gradient descent lies below $h_{0}=CR/M$, where $\nabla E$ is analytic and bounded by M in a ball of radius $R$ around the initialization point and where $C$ depends on the Runge-Kutta method only, which can be estimated for gradient descent. We call this the moderate learning rate regime.
```

## Remarks

- This is a condition on the regime of the step size, not a hypothesis of Theorem 3.1: the theorem's only hypothesis is that the loss is sufficiently differentiable ([[Sufficiently differentiable loss]]). Remark 3.2 of the source gives this bound.
- The bound depends on the initialization: the ball of radius `R` is centred on the initialization point, so the regime is a condition on where the run starts as well as on the step size.
- The source writes that computing `h_0` in general is difficult and beyond its scope, and that its experiments suggest the regime overlaps substantially with the learning rates used in deep learning.
