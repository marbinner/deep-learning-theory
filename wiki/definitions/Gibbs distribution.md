---
type: definition
kind: object
summary: The probability distribution on the parameters whose density is proportional to the exponential of minus the inverse temperature times the training objective.
review: draft
---

For a training objective $\mathcal{L}$ and an inverse temperature $\beta>0$, the **Gibbs distribution** is the probability distribution on the parameter space with density

$$\mu_\beta(\theta) = \frac{1}{Z_\beta} \exp\bigl(-\beta \mathcal{L}(\theta)\bigr), \qquad Z_\beta = \int_{\mathbb{R}^p} \exp\bigl(-\beta \mathcal{L}(\theta)\bigr) \, \mathrm{d}\theta,$$

when the normalizing constant $Z_\beta$ is finite. The density is larger where the objective is smaller, and $\beta$ sets how sharply it concentrates there.

> [!notation]
> - $\mu_\beta$ — the Gibbs distribution at inverse temperature $\beta$.
> - $\beta$ — the inverse temperature of the Gibbs distribution.
> - $Z_\beta$ — the partition function: the normalizing constant of the Gibbs distribution.
