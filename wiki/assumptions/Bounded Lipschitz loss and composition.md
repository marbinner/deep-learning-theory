---
type: assumption
summary: The loss is bounded and Lipschitz in its prediction, every task function is Lipschitz, and every composite is bounded.
axis: objective
source: "[[tripuraneni2020theory]]"
locator: "Assumption 1"
review: draft
---

The loss is bounded and is Lipschitz in its prediction; every function in the class $\mathcal{F}$ is Lipschitz with respect to the Euclidean distance; and every composed function $f \circ g$ is bounded on the input space.

```quote
The loss function $\ell(\cdot,\cdot)$ is $B$-bounded, and $\ell(\cdot,y)$ is $L$-Lipschitz for all $y\in\mathcal{Y}$. [...] The function $f$ is $L(\mathcal{F})$-Lipschitz with respect to the $\ell_{2}$ distance, for any $f\in\mathcal{F}$. [...] The composed function $f\circ\mathbf{h}$ is bounded: $\sup_{\mathbf{x}\in\mathcal{X}}|f\circ\mathbf{h}(\mathbf{x})|\leq D_{\mathcal{X}}$, for any $f\in\mathcal{F},\mathbf{h}\in\mathcal{H}$.
```

> [!notation]
> - $g$ — the shared representation.

## Remarks

- The source writes the bound on the loss as `B`, its Lipschitz constant as `L`, the Lipschitz constant of the task functions as `L(F)` and the bound on the composite as `D_X`. This note states the condition without the constants, which no statement on this page needs.
- These are the regularity conditions under which the source's uniform-convergence bound is proved; they hold, for example, for a bounded Lipschitz loss on a compact input space.