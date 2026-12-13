---
type: assumption
summary: Training moves each parameter by the step size times its partial derivative divided by the absolute value of that derivative plus a fixed constant; it is Adam with both decay rates zero.
axis: algorithm
source: "[[thilak2022slingshot]]"
locator: "Section 3.1, the quadratic example"
implies: ["[[Adam]]"]
review: draft
---

Training starts from parameters $\theta_0 \in \mathbb{R}^p$ and moves every coordinate $j$ of them by

$$\theta_{t+1,j} = \theta_{t,j} - \eta\, \frac{g_{t,j}}{|g_{t,j}| + \xi}, \qquad g_t = \nabla \mathcal{L}(\theta_t),$$

with a step size $\eta > 0$ and a constant $\xi > 0$. This is the update of [[Adam]] with both decay rates zero: no momentum, and the square of the current gradient in place of its running average.

```quote
Consider optimizing the cost with adaptive optimization steps of the simple form $x_{t+1}=x_{t}-\mu\frac{g}{|g|+\epsilon}=x_{t}-\mu\frac{Ax_{t}+B}{|Ax_{t}+B|+\epsilon}$ where $\mu$ is a learning rate, and the division and absolute operations are taken element wise.
```

> [!notation]
> - $g_t$ — the gradient of the training objective at the parameters of step $t$; $g_{t,j}$ is its coordinate $j$.
> - $\xi$ — the constant added to the absolute value of each coordinate of the gradient in the denominator.

## Remarks

- No coordinate moves by $\eta$ or more in one step, whatever the gradient.
- Where $|g_{t,j}|$ is much smaller than $\xi$, the step is close to that of [[Gradient descent (definition)|gradient descent]] with the step size $\eta/\xi$. Where it is much larger, the step is close to $\eta$ times the sign of the gradient, as in [[Sign descent (definition)|sign descent]].
- The source writes the step size as `\mu` and the constant as `\epsilon`. This note writes them $\eta$ and $\xi$, as [[Adam]] does.
