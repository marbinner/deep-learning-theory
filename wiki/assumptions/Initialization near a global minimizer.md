---
type: assumption
summary: The initial parameters are close to a global minimizer of the training objective, close enough that a result under this condition can start its analysis there.
axis: initialization
review: draft
---

The initial parameters $\theta_0$ lie close to a global minimizer $\theta^\star$ of the training objective, close enough that a result under this condition can treat the trajectory as starting at that minimizer and can state its distance in terms of the quantities of its setting. The condition says nothing about how the parameters were initialized beyond that distance.

## Remarks

- The condition is about the start of training and not about the initialization scheme: a random initialization that happens to land near a minimizer meets it, and a small-norm initialization that does not, does not.
- [[Initialization at a zero-training-error global minimizer]] is the stronger case in which the distance is zero and the training error is zero.
- A result that states a bound on the distance states it in its own text; this note only fixes that the start is near a global minimizer.