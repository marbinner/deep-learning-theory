---
type: definition
kind: procedure
aliases: [SGD with momentum, Momentum SGD]
summary: Stochastic gradient descent whose step is along a running sum of the past stochastic gradients, each weighted down by a constant factor for every step since.
axis: algorithm
uses: ["[[Stochastic gradient descent (definition)]]"]
review: draft
---

**Stochastic gradient descent with momentum** keeps a velocity $u_t$ beside the parameters, with $u_0 = 0$, and iterates

$$u_t = \rho \, u_{t-1} + g_t, \qquad \theta_t = \theta_{t-1} - \eta_t \, u_t ,$$

where $g_t$ is the stochastic gradient of [[Stochastic gradient descent (definition)|stochastic gradient descent]] at step $t$, $\eta_t$ is the learning rate at step $t$, and $\rho \in [0, 1)$ is the momentum parameter.

> [!notation]
> - $u_t$ — the velocity at step $t$: the sum of the stochastic gradients up to that step, each weighted by a power of the momentum parameter.
> - $\rho$ — the momentum parameter.

## Remarks

- With $\rho = 0$ the iteration is stochastic gradient descent.
- Software differs in the form of the iteration. Some multiply the gradient by the learning rate before it enters the velocity, $u_t = \rho \, u_{t-1} + \eta_t \, g_t$ and $\theta_t = \theta_{t-1} - u_t$. With a constant learning rate the two forms give the same parameters. A source that reports only the momentum parameter does not say which form it ran.
- What momentum does to training is the subject of [[Momentum]].
