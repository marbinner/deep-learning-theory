---
type: assumption
aliases: [Decaying step size, Step size proportional to one over the step]
summary: The learning rate never increases and is at most a constant divided by the step number.
axis: algorithm
source: "[[hardt2016train]]"
locator: "Theorem 3.12"
review: draft
---

The learning rate is non-increasing in the step and satisfies

$$\eta_t \le \frac{c}{t}$$

for a constant $c > 0$ and every step $t \ge 1$. The constant $c$ is a property of the run and a result that holds under this condition states it or leaves it free.

```quote
Suppose that we run SGM for $T$ steps with
monotonically non-increasing step sizes $\alpha_{t}\leq c/t.$
```

> [!notation]
> - $c$ — the constant of the step-size schedule: the step size is at most $c/t$.

## Remarks

- The source writes the step size `α_t`; the wiki writes $\eta_t$.
- The condition is what makes the stability bound of a smooth non-convex objective decay with the number of steps: the step size falls fast enough that the drift caused by one changed example is eventually outweighed by the averaging over many examples.
- A constant step size is not a special case of it, so a result that needs a constant step size states that condition instead, as [[Step sizes at most two over the Lipschitz constant]].