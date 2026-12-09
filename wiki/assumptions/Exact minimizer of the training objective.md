---
type: assumption
summary: The fitted parameters are an exact minimizer of the training objective, however they are computed.
axis: algorithm
review: draft
---

The fitted parameters are an exact global minimizer of the training objective $\mathcal{L}$. Nothing is assumed about how the minimizer is computed: a statement under this condition is about the minimizer and not about the iterates of an optimizer.

## Remarks

When the minimizer is unique, as it is for a ridge penalty $\lambda > 0$ on a model that is linear in its parameters, the condition fixes the estimator. When it is not, a result says which minimizer it means: the [[minimum-norm least squares estimator]] is one such choice.
