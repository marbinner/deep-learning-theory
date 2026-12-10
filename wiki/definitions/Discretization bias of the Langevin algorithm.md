---
type: definition
kind: quantity
summary: The distance between the stationary distribution of the Langevin algorithm at a finite step size and the Gibbs distribution it discretizes.
review: draft
---

For the [[Unadjusted Langevin algorithm|unadjusted Langevin algorithm]] at constant step size $\eta$ and inverse temperature $\beta$, the **discretization bias** is the total variation distance between its stationary distribution and the [[Gibbs distribution]]:

$$\delta_\eta = \sup_{\mathcal{A}} \bigl| \nu_{\eta}(\mathcal{A}) - \mu_\beta(\mathcal{A}) \bigr|,$$

where $\nu_{\eta}$ is the stationary distribution of the algorithm and the supremum is over the measurable sets $\mathcal{A}$ of parameters. It is zero exactly when the algorithm's stationary distribution is the Gibbs distribution.

> [!notation]
> - $\delta_\eta$ — the discretization bias at step size $\eta$.
> - $\nu_{\eta}$ — the stationary distribution of the unadjusted Langevin algorithm at step size $\eta$.
> - $\mathcal{A}$ — a measurable set of parameters.
