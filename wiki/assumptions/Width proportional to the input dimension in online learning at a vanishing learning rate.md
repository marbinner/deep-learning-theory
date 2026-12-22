---
type: assumption
summary: "The width of the trained network and of the teacher grows in proportion to the input dimension, and the learning rate of online SGD tends to zero as they grow."
axis: regime
source: "[[zhou2026mesoscopic]]"
locator: "Section II.1, Scaling regime"
review: draft
---

The width and the input dimension go to infinity together, $m, d \to \infty$ with $m/d$ converging to a positive constant. The learning rate tends to zero in this limit, at a rate that depends on the phase of training: $\eta = 1/\log d$ is enough while two statistics describe the dynamics, and a smaller rate may be needed later.

```quote
Since $\gamma$ is fixed, powers of $k$ and $d$ are interchangeable in asymptotic statements; we write size exponents in powers of $k$. We take the learning rate to vanish in the extensive-width limit, $\eta\to 0$ as $d\to\infty$; the required rate depends on the dynamical regime.
```

## Remarks

- There is no number of training examples in the condition, because each step uses a new one. The number of examples is the number of steps.
- [[Width and input dimension grow together]] is the case of equal sizes for a deep network.
