---
type: assumption
summary: The convex linear transformer is trained by gradient descent with a constant step for unbounded time.
axis: algorithm
source: "[[frei2024trained]]"
locator: "Section 3.2, gradient descent update before Eq. (3.3)"
review: draft
---

The parameter matrix $A$ of [[Convex linear transformer for in-context classification|the convex linear transformer]] is trained by gradient descent with update $A_{t+1}=A_t-\eta\nabla_A\widehat{\mathcal{L}}(A_t)$ for a constant step size $\eta>0$, and training runs for unbounded time.

```quote
We are interested in the behavior of gradient descent on this objective,

$$W_{t+1}=W_{t}-\alpha\nabla\widehat{L}(W_{t}).$$
```

> [!notation]
> - $A$ — the trained matrix parameter of the convex linear transformer, with $A_t$ its value after $t$ gradient-descent steps; the source writes it `W`.
> - $\widehat{\mathcal{L}}$ — the empirical training objective on the pretraining tasks; the source writes it `\widehat{L}`.

## Remarks

- The source writes the parameter matrix `W` and the step size `\alpha`; this note writes $A$ and $\eta$.
- Convergence of the iterates is the separate result [[Gradient descent on the convex linear transformer converges in direction to the max-margin solution]], where the constant step is sufficiently small and the margin constraints in Eq. (3.3) are feasible.
