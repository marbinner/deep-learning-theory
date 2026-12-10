---
type: definition
kind: procedure
summary: Stochastic gradient descent with a positive-definite matrix in place of the scalar learning rate, so that each gradient is rescaled by that matrix.
axis: algorithm
source: "[[mandt2017stochastic]]"
locator: "Section 4.1"
review: draft
---

**Preconditioned stochastic gradient descent** is [[Stochastic gradient descent (definition)|stochastic gradient descent]] in which the scalar learning rate is replaced by a positive-definite matrix $\Phi$:

$$\theta_t = \theta_{t-1} - \Phi \, g_t,$$

where $g_t$ is the stochastic gradient at step $t$. The matrix rescales the gradient differently in different directions; a scalar learning rate is the special case $\Phi = \eta I$.

```quote
Furthermore, in this section we will consider a more general SGD scheme that may involve a preconditioning matrix $H$ instead of a scalar learning rate $\epsilon$
```

> [!notation]
> - $\Phi$ — the preconditioning matrix: a positive-definite matrix that replaces the scalar learning rate.

## Remarks

- The source writes the scalar learning rate as `ε` and the preconditioner as `H`; the update is the unnumbered equation before Theorem 1, and Equation (18) is the Lyapunov equation for the stationary covariance of the preconditioned process.
- With $\Phi = \eta I$ the definition is [[Stochastic gradient descent (definition)]] with a constant learning rate.
