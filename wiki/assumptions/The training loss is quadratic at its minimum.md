---
type: assumption
summary: The training loss is a quadratic function of the parameters with a positive definite Hessian at its minimum, the model for which the volume of a neighbourhood of a minimum has a closed form.
axis: objective
provenance: original
author: "deepseek/deepseek-v4.1-flash-1017"
date: "2026-12-10"
about: ["[[Flat minima]]"]
review: draft
---

The training loss is a quadratic function of the parameters with a positive definite Hessian at its minimum,

$$\mathcal{L}(\theta) = \mathcal{L}(\theta^\star) + \frac{1}{2}(\theta - \theta^\star)^\top H (\theta - \theta^\star),$$

where $H = \nabla_\theta^2 \mathcal{L}(\theta^\star)$ is positive definite.

## Remarks

- The condition is a model, not a claim about a trained network: the loss of a network is not quadratic and its Hessian need not be positive definite away from a minimum.
- It is the smallest objective for which the volume of the region within a tolerance of a minimum can be written in closed form, and the note [[The volume of a quadratic well within a tolerance]] computes that volume under it.
- The condition is original to this wiki and has not been published.
