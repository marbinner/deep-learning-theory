---
type: assumption
aliases: [Robust smoothness after removing a few coordinates]
summary: After removing a small fraction of the coordinates, the remaining Hessian has a spectral norm far below the smoothness constant of the whole objective.
axis: objective
source: "[[pan2023toward]]"
locator: "Theorem 1 (informal), with the statement of Theorem 2 in Appendix A"
review: draft
---

Let the training objective $\mathcal{L}$ be non-convex with a Lipschitz gradient of constant $U$ ([[Lipschitz gradient of the training objective]]). Then there exist a fraction $0 < \varepsilon < 1$ and a constant $\kappa \ll U$ such that, at every point $\theta$ the iterates visit, removing the $\varepsilon$-fraction of coordinates on which the coordinates are largest leaves the remaining Hessian with spectral norm at most $\kappa$: the curvature that sets the step size of gradient descent is carried by a small fraction of the coordinates, and the rest of the coordinates are much flatter.

```quote
Suppose $f$ is non-convex and $L$-smooth, and there exists $0<\varepsilon<1$ and $\ell\ll L$ such that for every $x$, after removing $\varepsilon$-fraction of the coordinates, the remaining Hessian has spectral norm at most $\ell$.
```

> [!notation]
> - $\varepsilon$ — the fraction of coordinates that is removed and, in the gradient condition, the fraction that may be approximately zero.
> - $\kappa$ — the spectral norm of the Hessian after those coordinates are removed, much smaller than the smoothness constant of the whole objective; the source writes it `$\ell$`.

## Remarks

- The source writes the objective `f`, the smoothness constant `L` and the small Hessian norm `ℓ`; this note writes the objective $\mathcal{L}$, the constant $U$ and the norm $\kappa$, because the wiki gives `$\ell$` to the loss on one example and `$\lambda$` to the strength of a penalty.
- The theorem that uses this condition additionally assumes that the gradient is not concentrated on a small set of coordinates and that its norm is large relative to the clipping threshold; those are conditions of the algorithm and of the gradient, not of the objective, and the note [[The gradient is spread over a large fraction of the coordinates]] records them.
- The source supports the condition with a Gauss-Newton approximation of the Hessian of a BERT classifier, in which removing 1% to 2.5% of the coordinates improves the smoothness by a factor of 2 to 3 (Appendix D); it does not derive the condition from the architecture of a transformer.
- The condition is a property of the objective at the points the iterates visit, not of a single point: it is assumed at every $x$, as the quote says.
