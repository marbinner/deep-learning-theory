---
type: definition
aliases: [Heavy Ball method, HB]
summary: "Polyak's heavy ball method: gradient descent plus a multiple of the last step, with a momentum parameter in the unit interval."
kind: procedure
source: "[[wang2021quickly]]"
locator: "Algorithm 1"
about: ["[[Momentum]]"]
review: draft
---

The heavy ball method (Polyak's heavy ball, HB) minimizes a differentiable training objective $\mathcal{L}$ by the update

$$\theta_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t) + \beta (\theta_t - \theta_{t-1}),$$

with $\theta_0 = \theta_{-1}$, a step size $\eta > 0$ and a momentum parameter $\beta \in [0, 1]$. The term $\beta (\theta_t - \theta_{t-1})$ is the momentum: a multiple of the step taken at the last iteration. At $\beta = 0$ the update is [[Gradient descent (definition)|gradient descent]]; the stochastic version, in which the gradient is the gradient of the loss on a minibatch, is [[Stochastic gradient descent with momentum]].

```quote
Required: step size $\eta$ and momentum parameter $\beta\in[0,1]$. Init: $w_{0}=w_{-1}\in\mathbb{R}^{d}$. for $t=0$ to $T$ do. Update iterate $w_{t+1}=w_{t}-\eta\nabla f(w_{t})+\beta(w_{t}-w_{t-1})$. end for.
```

> [!notation]
> - $\beta$ — the momentum parameter, a number in $[0,1]$.

## Remarks

- The source writes the update as Algorithm 1 of [[wang2021quickly]], with the iterate `w` and the objective `f`; the wiki writes $\theta$ and $\mathcal{L}$, and the quote keeps the source's letters. Algorithm 2 of the same paper keeps a running momentum $m_t = \beta m_{t-1} + \nabla f(w_t)$ and takes the step $w_{t+1} = w_t - \eta m_t + \beta (w_t - w_{t-1})$, which is the same sequence.
- The momentum parameter is written $\rho$ in [[Stochastic gradient descent with momentum]]; the two definitions are the same update, and this note is the deterministic one.
- Nesterov's accelerated gradient is the heavy ball update with the gradient evaluated at a point extrapolated by the momentum; the two-step form that the network result uses is recorded in [[Nesterov accelerated gradient update]].
