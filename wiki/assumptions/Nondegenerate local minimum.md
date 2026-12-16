---
type: assumption
summary: The training objective has a local minimum at which the Hessian is invertible, so every eigenvalue of the Hessian is nonzero.
axis: objective
source: "[[hu2017diffusion]]"
locator: "Section 4.1, before Theorem 2"
review: draft
---

The training objective $\mathcal{L}$ has a local minimum at $\theta^\star$ at which the Hessian is invertible:

$$\det\nabla_\theta^2\mathcal{L}(\theta^\star)\neq 0 .$$

Every eigenvalue of the Hessian at $\theta^\star$ is then nonzero, so the minimum is nondegenerate in the sense of the source.

```quote
Suppose without loss of generality that $x_*=0$ is a non–degenerate local minimizer (otherwise, consider the shifted function $F(x+x_*)$).
```

## Remarks

- The source states the condition with the local minimizer at the origin and writes the objective as `F`; the wiki writes $\mathcal{L}$ and lets the minimizer be $\theta^\star$.
- This is stronger than [[A minimum with a nonzero Hessian]]: that condition only says the Hessian is not the zero matrix, while here no eigenvalue vanishes. In particular the Hessian is positive definite at the local minimum because the critical point is a minimum.
