---
type: assumption
summary: The step size of stochastic gradient descent is a small scale times a bounded Lipschitz function of the training time, so a constant small step size qualifies.
axis: algorithm
source: "[[ferbach2024proving]]"
locator: "Equation 4 and Assumption 1"
review: draft
---

The step size, the learning rate at step $k$, is $\eta_k = \varepsilon\, \xi(k \varepsilon)$, where $\varepsilon > 0$ is a small scale and $\xi$ is a positive, bounded and Lipschitz function of the training time. A statement that uses the condition fixes how small $\varepsilon$ has to be.

> [!notation]
> - $\varepsilon$ — the scale of the step sizes.
> - $\xi$ — the profile of the step sizes over the training time.

```quote
Assumption 1 imposes that the step size is of order ${\mathcal{O}}(\varepsilon)$ and its variations are of order ${\mathcal{O}}(\varepsilon^{2})$. Constant step size $\varepsilon$ will work.
```

## Remarks

The source writes the step size as `s_k = ε ξ(kε)`. The training time after $k$ steps is the sum of the step sizes, about $k \varepsilon$ times the average of $\xi$.
