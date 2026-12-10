---
type: assumption
summary: "The weight vector has exactly $\\rho d$ nonzero coordinates, which the perceptron may choose from among the $d$ coordinates."
axis: architecture
source: "[[xu2025storage]]"
locator: "Section 2, after Eq. (1)"
review: draft
---

A weight vector of the perceptron is **$\rho$-sparse**: exactly $\rho d$ of its $d$ coordinates are nonzero, $0 < \rho \le 1$, and which coordinates those are is chosen from among the $d$ coordinates. The remaining coordinates are zero and contribute nothing to the prediction, so the perceptron classifies through the $\rho d$ selected coordinates alone.

```quote
under the sparsity constraint that the number of nonzero components of $\bm{w}$ is $N\rho$, where $0<\rho\leq 1$, for typical random datasets $\xi^{P}$.
```

> [!notation]
> - $\rho$ — the variable selection ratio: the fraction $\rho d / d$ of the coordinates of the weight vector that may be nonzero; the source writes `N\rho` for the number of them.

## Remarks

- The source states the constraint with the input dimension written as `N`; this note writes it $d$, the wiki's input dimension.
- The condition fixes the architecture of the weight vector only: how many coordinates may be nonzero, not which. The choice of which coordinates are nonzero is left free and is what the variable-selection capacity result optimises over.