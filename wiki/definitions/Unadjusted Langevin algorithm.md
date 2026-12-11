---
type: definition
kind: procedure
axis: algorithm
summary: The Euler discretization of the overdamped Langevin diffusion, which moves the parameters against the gradient and adds Gaussian noise at every step.
review: draft
---

The **unadjusted Langevin algorithm** at inverse temperature $\beta>0$ and constant step size $\eta>0$ starts from parameters $\theta_0$ and iterates

$$\theta_t = \theta_{t-1} - \eta \, \nabla_\theta \mathcal{L}(\theta_{t-1}) + \sqrt{2\eta/\beta} \, \xi_t, \qquad t = 1, 2, 3, \dots,$$

where $\xi_t$ is a standard Gaussian vector in $\mathbb{R}^p$, independent across steps. It is the Euler–Maruyama discretization of the [[Overdamped Langevin diffusion|overdamped Langevin diffusion]] at the same inverse temperature. The word *unadjusted* says that no Metropolis–Hastings correction is added, so the chain is not, in general, reversible with respect to the [[Gibbs distribution]] at a finite step size.

> [!notation]
> - $\xi_t$ — the standard Gaussian noise added at step $t$.
