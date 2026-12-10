---
type: assumption
summary: The learning rate, the momentum parameter and the weight decay are the same at every step of training, the setting of the source's update equation.
axis: algorithm
source: "[[kunin2024limiting]]"
locator: "Section 4, Eq. (2)"
review: draft
---

The training runs [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]] at a constant learning rate $\eta$, a constant momentum parameter $\beta$ and a constant weight decay $\lambda$, with the update

$$v_{k+1} = \beta v_k - g(\theta_k) - \lambda \theta_k, \qquad \theta_{k+1} = \theta_k + \eta v_{k+1},$$

where $g$ is the gradient of the loss on the batch and $v_k$ the velocity at step $k$.

```quote
The gradient descent update with learning rate $\eta$, momentum $\beta$, and weight decay$\lambda$ is given by

$$v_{k+1}=\beta v_{k}-g(\theta_{k})-\lambda\theta_{k},\qquad\theta_{k+1}=\theta_{k}+\eta v_{k+1},$$

(2)

where we initialize the network such that $v_{0}=0$ and $\theta_{0}$ is the parameter initialization.
```

> [!notation]
> - $v_k$ — the velocity at step $k$: the momentum buffer, the last step plus a fraction of every earlier one.
> - $\beta$ — the momentum parameter: the factor by which the velocity of the last step is multiplied at every step.

## Remarks

- The source writes the velocity with the gradient subtracted from it, so the step is $+\eta v_{k+1}$: the velocity is the step divided by the learning rate exactly. The wiki's [[Stochastic gradient descent with momentum]] writes $u_t = \rho u_{t-1} + g_t$, which differs from $v_k$ by the factor $-1$ and by the weight decay, which the wiki's definition leaves out.
- Constant hyperparameters are what let the source read the update as the discretization of one equation with fixed coefficients; a schedule makes the coefficients time-dependent and the closed-form solutions of the source no longer apply.
- The weight decay enters as an additive penalty on the parameters, the same $\lambda$ as in ridge regularization.
