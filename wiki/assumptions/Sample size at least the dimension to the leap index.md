---
type: assumption
summary: The batch of a gradient step is at least a constant times the input dimension raised to the leap index of the target.
axis: regime
source: "[[dandi2023how]]"
locator: "Theorem 5, Section 3.3"
review: draft
---

The input dimension $d$ grows and the batch of the gradient step is at least of the order of the dimension raised to the [[Leap index|leap index]] $q$ of the target,

$$n = \Omega(d^{q}).$$

The batch is the sample size of the step, and it is also the sample size of the whole procedure: the second layer is fitted on a separate batch of the same order.

```quote
On the other hand, when $n=\Omega(d^{\ell})$, we are able to characterize exactly what is being learned in one gradient step.
```

> [!notation]
> - $q$ — the leap index of the target.

## Remarks

- The source writes the leap index as `\ell`; this note writes $q$, because $\ell$ is the loss in this wiki's notation.
- This is the batch size at which the first gradient step can learn the degree-$q$ component of the target; it is a power of the dimension set by the target, not a fixed ratio of the sample size to the dimension, so it does not imply [[Proportional asymptotics]] and is not implied by it.
- Its complement on the same part of the setup is [[Sample size below the dimension to the leap index]], which is the batch size at which the step learns nothing.
