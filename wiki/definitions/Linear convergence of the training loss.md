---
type: definition
kind: property
summary: A training run converges linearly when its training loss falls by a fixed factor at every step.
review: draft
---

**Linear convergence of the training loss** is the property of a training run whose training loss falls by a fixed factor at every step: with $\mathcal{L}(\theta_t)$ the training objective at the parameters after $t$ steps,

$$\mathcal{L}(\theta_t) \le (1 - \rho)^t\, \mathcal{L}(\theta_0)$$

for every step $t$, for a rate $\rho \in (0, 1]$ that does not depend on $t$. The loss falls below any fraction of its initial value within a number of steps proportional to the logarithm of the reciprocal of that fraction and to $1/\rho$.

> [!notation]
> - $\rho$ — the rate: the constant fraction of the loss that one step removes.

## Remarks

- The property is about the optimisation run, not about the test error: a run can converge linearly to zero training loss and have a large test loss.
- A rate that is only asymptotic, or that holds up to a term that does not vanish, is not this property.
