---
type: assumption
summary: The point is a local minimum of the training objective at which the Hessian of the loss is not the zero matrix.
axis: objective
source: "[[dinh2017sharp]]"
locator: "Theorem 4"
review: draft
---

The training objective $\mathcal{L}$ has a local minimum at $\theta^\star$ whose Hessian is not the zero matrix,

$$\nabla_\theta^2 \mathcal{L}(\theta^\star) \neq 0 .$$

The condition is what makes a statement about the curvature at a minimum non-vacuous: at a minimum whose Hessian vanishes, every direction is flat to second order, and a bound on the curvature says nothing.

```quote
and critical point $\theta=(\theta_{1},\theta_{2})$ being a minimum for $L$, such that $(\nabla^{2}L)(\theta)\neq 0$
```

## Remarks

- The source states the condition inside Theorem 4 for a one-hidden-layer rectified network. It is a condition on the objective alone, and any statement that compares the curvature of minima can name it.
- A minimum with a nonzero Hessian has at least one direction of nonzero curvature; the condition does not say that the Hessian is positive definite, and it does not bound the curvature from above or below.
