---
type: definition
kind: quantity
aliases: [Gradient norm of an iterate]
summary: The size of the gradient of the training objective at the parameters of an iterate, the measure of progress that the exact bounds of gradient descent are stated in.
review: draft
---

For the parameters $\theta_i$ of the $i$-th iterate of [[Gradient descent (definition)|gradient descent]], the **gradient norm** is

$$g_i = \left\lVert \nabla_\theta \mathcal{L}(\theta_i) \right\rVert ,$$

the Euclidean norm of the gradient of the training objective at those parameters. A result that bounds the progress of gradient descent on a non-convex objective bounds its smallest value over the iterates,

$$g_N^{\min} = \min_{0 \le i \le N} g_i ,$$

and often the square of it, divided by twice the upper curvature bound, as in [[Gradient descent with a constant step size has an exact worst-case bound on the gradient norm]].

> [!notation]
> - $g_i$ — the gradient norm at the $i$-th iterate.

## Remarks

- A gradient norm of zero is a stationary point, so a bound on the smallest gradient norm is a bound on how close the iterates come to being stationary; it is not a bound on the distance to a minimizer, which needs the minimizer to be known.
- The square of the gradient norm divided by twice the upper curvature bound is the quantity the exact bounds of [[rotaru2024exact]] are stated in; the source says it chose the gradient norm because the gap to the minimizer needs the minimizer, and because the gradient norm can be measured along the run.