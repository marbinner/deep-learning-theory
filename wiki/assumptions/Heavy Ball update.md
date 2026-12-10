---
type: assumption
aliases: [Heavy Ball with a step size and a momentum parameter]
summary: The iterate follows the heavy ball update, gradient descent plus a multiple of the last step, with a step size and a momentum parameter fixed before training.
axis: algorithm
source: "[[wang2021quickly]]"
locator: "Algorithm 1"
review: draft
---

The iterate at step $t+1$ is the previous iterate, minus the step size $\eta$ times the gradient of the objective at the previous iterate, plus the momentum parameter $\beta$ times the step that was just taken:

$$\theta_{t+1} = \theta_t - \eta \nabla_\theta \mathcal{L}(\theta_t) + \beta (\theta_t - \theta_{t-1}),$$

with the first step $\theta_0 = \theta_{-1}$, the step size $\eta$ positive, and the momentum parameter $\beta$ in $[0, 1]$. The objective $\mathcal{L}$ is differentiable and its gradient is evaluated on the iterate $\theta_t$ itself.

```quote
Required: step size $\eta$ and momentum parameter $\beta\in[0,1]$. Init: $w_{0}=w_{-1}\in\mathbb{R}^{d}$. for $t=0$ to $T$ do. Update iterate $w_{t+1}=w_{t}-\eta\nabla f(w_{t})+\beta(w_{t}-w_{t-1})$.
```

> [!notation]
> - $\beta$ — the momentum parameter, a number in $[0,1]$.

## Remarks

- This is the deterministic heavy ball method of [[wang2021quickly]], Polyak's method, written with the wiki's $\eta$ for the step size, $\theta$ for the iterate and $\beta$ for the momentum parameter. The source writes the iterate `w` and the objective `f`; the wiki writes $\theta$ and $\mathcal{L}$, and this note keeps the source's letters inside the quote only.
- [[Stochastic gradient descent with momentum]] is the same update where the gradient is the gradient of the loss on a minibatch, which is noisy; its momentum parameter is written `rho` there. A result that names both assumes them separately: a deterministic result holds with the update above, a stochastic one with the minibatch gradient.
- The source states the update twice, once adding the momentum term to the gradient step and once keeping a running momentum; the two are equivalent, and the note above is the first form.
