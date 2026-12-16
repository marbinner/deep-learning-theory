---
type: assumption
summary: "The feature responses are taken at a stationary optimum of the ridge-regularized cross-entropy loss, where the gradient with respect to the parameters vanishes."
axis: [algorithm, trajectory]
source: "[[pezeshki2021gradient]]"
locator: "Definition 2"
review: draft
---

The learned feature responses are evaluated at a training optimum $\theta^\star$, a solution of $\nabla_\theta\mathcal{L}(\theta)=0$ for the [[Ridge-regularized binary cross-entropy loss]]. The source derives the optimum from continuous-time gradient ascent on the dual variable of the same loss.

```quote
Let $z_{j}^{*}$ denote the model’s response to feature $j$ at training optimum $\theta^{*}$ [...] Training optimum refers to the solution to $\nabla_{\mbox{\boldmath\(\theta\)}}\mathcal{L}(\mbox{\boldmath\(\theta\)})=0$.
```

> [!notation]
> - $z_j^\star$ — the model's response to feature $j$ at the optimum.

## Remarks

The source studies the coupled dynamics of the dual variable under gradient ascent and shows that the fixed point is attractive in its perturbation approximation (Theorem 1), then evaluates the response at that fixed point. The theorem itself is about the optimum; it does not assert convergence from every initialization.
