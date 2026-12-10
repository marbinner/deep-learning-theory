---
type: assumption
aliases: [Step size at most two over the Lipschitz constant]
summary: Every step size is at most two over the constant of the Lipschitz gradient of the loss on every example.
axis: algorithm
source: "[[hardt2016train]]"
locator: "Theorem 3.8"
review: draft
---

At every step $t$ the learning rate satisfies

$$0 \le \eta_t \le \frac{2}{\Lambda} ,$$

where $\Lambda$ is the constant of [[Lipschitz gradient of the loss on every example]]. The rates may change from step to step; what the condition fixes is that none of them exceeds the threshold. For a convex objective the gradient step is then non-expansive, which is the property the stability proof uses.

```quote
Suppose that we run SGM with step
sizes $\alpha_{t}\leq 2/\beta$ for $T$ steps.
```

## Remarks

- The source writes the step sizes `α_t` and the smoothness constant `β`; the wiki writes $\eta_t$ and takes the constant $\Lambda$ from [[Lipschitz gradient of the loss on every example]].
- For a constant step size this is the same inequality as [[Constant step size below the stability threshold]], which states it for the curvature of the training objective; the condition here allows the step size to vary, as the source's stability theorem does.
- The bound is the one below which one gradient step cannot increase a smooth convex objective; above it, training is in the regime of the [[Edge of stability]].