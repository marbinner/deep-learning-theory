---
type: definition
kind: procedure
axis: algorithm
summary: The Langevin algorithm with the gradient of the objective replaced by an unbiased estimate on a minibatch, which is stochastic gradient Langevin dynamics.
review: draft
---

**Stochastic gradient Langevin dynamics** (SGLD) at inverse temperature $\beta>0$ and step size $\eta>0$ starts from parameters $\theta_0$ and iterates

$$\theta_t = \theta_{t-1} - \eta \, g_t + \sqrt{2\eta/\beta} \, \xi_t, \qquad t = 1, 2, 3, \dots,$$

where $g_t$ is an unbiased estimate of $\nabla_\theta \mathcal{L}(\theta_{t-1})$, computed from a minibatch of the training sample at step $t$, and $\xi_t$ is a standard Gaussian vector in $\mathbb{R}^p$. It is the [[Unadjusted Langevin algorithm|Langevin algorithm]] with the exact gradient replaced by the [[Stochastic gradient descent (definition)|stochastic gradient]].

> [!notation]
> - $g_t$ — the stochastic gradient at step $t$: the average gradient of the loss on the batch.
