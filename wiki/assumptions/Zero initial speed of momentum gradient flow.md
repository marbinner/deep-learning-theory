---
type: assumption
summary: Momentum gradient flow starts from the initial parameters at rest, with zero time derivative.
axis: initialization
source: "[[papazov2024leveraging]]"
locator: "Section 3.2, below Eq. (4)"
review: draft
---

[[Momentum gradient flow|Momentum gradient flow]] starts from position $\theta_0$ with zero initial speed: $\dot{\theta}_0 = 0$.

```quote
We initialise the flow with zero speed $\dot{u}_{0}=\dot{v}_{0}=0$, and apart from requiring the quantity[...]we impose no further constraints on the weight initialisations $(u_{0},v_{0})$.
```

> [!notation]
> - $\dot{\theta}_0$ — the initial time derivative of the parameters, taken to be zero.

## Remarks

- With zero initial speed, the initial condition of a second-order momentum flow is the same as for [[Gradient flow (definition)|gradient flow]]; the difference between the two flows comes only from the inertia term, not from an initial drift.
- For least squares, [[papazov2024leveraging]] shows that the selected interpolator depends on the effective initialization $\theta_0 + \tau \dot{\theta}_0$, where $\tau$ is the [[Momentum gradient flow|momentum flow parameter]], so setting $\dot{\theta}_0 = 0$ removes the momentum dependence there.
