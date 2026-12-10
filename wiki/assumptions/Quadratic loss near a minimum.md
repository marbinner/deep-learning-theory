---
type: assumption
summary: In the region where the iterates settle, the loss is a positive-definite quadratic function of the parameters whose minimum is taken to be at the origin.
axis: objective
source: "[[mandt2017stochastic]]"
locator: "Section 3.2, Assumption 4"
review: draft
---

In the region where the stationary distribution of the iterates is concentrated, the loss is well approximated by the quadratic function

$$\mathcal{L}(\theta) = \frac{1}{2} \theta^{\top} A \theta,$$

with $A$ a symmetric positive-definite matrix, which is the Hessian of the loss at its minimum; the minimum is taken to be at $\theta = 0$ without loss of generality.

```quote
We assume that the stationary distribution of the iterates is constrained to a region where the loss is well approximated by a quadratic function, [...] (Without loss of generality, we assume that a minimum of the loss is at $\theta=0$.) We also assume that $A$ is positive definite. [...] The symmetric matrix $A$ is thus the Hessian at the optimum.
```

> [!notation]
> - $A$ — the Hessian of the loss at its minimum, a symmetric positive-definite matrix.

## Remarks

- The source writes the minimum at the origin and the loss there as zero; a constant added to the loss does not change its gradient, so the condition is about the shape of the loss near the minimum and not about its value there. It is weaker than [[Quadratic loss around a minimum with zero loss]], which adds that the minimum is at zero loss.
- The source justifies the condition by the exponential exit time of a stochastic process from a deep minimum, which keeps the iterates near one minimum for long enough that the quadratic approximation holds (Section 3.2).
