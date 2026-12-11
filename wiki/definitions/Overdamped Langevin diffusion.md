---
type: definition
kind: procedure
axis: algorithm
summary: The stochastic differential equation that moves the parameters against the gradient of the objective and adds Gaussian noise whose strength is set by the inverse temperature.
review: draft
---

At the inverse temperature $\beta>0$ of the [[Gibbs distribution]], the **overdamped Langevin diffusion** is the stochastic differential equation

$$\mathrm{d}\theta_t = -\nabla_\theta \mathcal{L}(\theta_t) \, \mathrm{d}t + \sqrt{2/\beta} \, \mathrm{d}\mathcal{W}_t, \qquad t \ge 0,$$

where $\mathcal{W}_t$ is a standard Brownian motion in $\mathbb{R}^p$. The first term is the gradient flow of the objective, and the second is the noise that the temperature adds.

> [!notation]
> - $\mathcal{W}_t$ — a standard Brownian motion in $\mathbb{R}^p$: its increments over disjoint intervals are independent Gaussian vectors, and the increment over an interval of length $t$ has mean zero and covariance $t I_p$.
