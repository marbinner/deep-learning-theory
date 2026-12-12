---
type: definition
kind: procedure
family: optimizer
summary: A stochastic optimizer that keeps running averages of the gradient and of its square and divides the step in each coordinate by the square root of the second.
aliases: [Adaptive moment estimation]
axis: algorithm
source: "[[kingma2015adam]]"
locator: "Algorithm 1"
review: draft
---

**Adam** keeps a running average of the stochastic gradient and one of its entrywise square, and scales the step in each coordinate by them. With $g_t$ the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], it starts from $\mu_0 = \nu_0 = 0$ and iterates

$$\mu_t = \beta_1 \mu_{t-1} + (1 - \beta_1) \, g_t, \qquad \nu_t = \beta_2 \nu_{t-1} + (1 - \beta_2) \, g_t^2,$$

$$\theta_t = \theta_{t-1} - \eta \, \frac{\mu_t / (1 - \beta_1^t)}{\sqrt{\nu_t / (1 - \beta_2^t)} + \xi} ,$$

where the square, the square root and the division act on each coordinate, $\beta_1^t$ and $\beta_2^t$ are the $t$-th powers of the decay rates $\beta_1, \beta_2 \in [0, 1)$, and $\xi > 0$ is a small constant.

> [!notation]
> - $\mu_t$ — the running average of the gradient.
> - $\nu_t$ — the running average of the entrywise square of the gradient.
> - $\beta_1$ — the decay rate of the average of the gradient.
> - $\beta_2$ — the decay rate of the average of the squared gradient.
> - $\xi$ — the constant that keeps the denominator away from zero.

```quote
We introduce Adam, an algorithm for first-order gradient-based optimization of stochastic objective functions, based on adaptive estimates of lower-order moments.
```

## Remarks

- The divisions by $1 - \beta_1^t$ and $1 - \beta_2^t$ correct the bias that the two averages have from starting at zero.
- The source gives as good default settings, for the machine learning problems it tested, a learning rate of 0.001, $\beta_1 = 0.9$, $\beta_2 = 0.999$ and $\xi = 10^{-8}$.
- The source writes the learning rate as `α`, the two averages as `m_t` and `v_t`, and the constant in the denominator as `ε`.
