---
type: definition
kind: procedure
aliases: [Sign descent]
summary: The update that moves each coordinate by the sign of its gradient, one step size for the whole vector.
axis: algorithm
source: "[[balles2017dissecting]]"
locator: "Section 1.2"
review: draft
---

**Sign descent** is the update that in every step multiplies the gradient by its entrywise sign and takes one step of size $\eta$ in that direction: with $g_t$ the gradient or the stochastic gradient at step $t$, as in [[Stochastic gradient descent (definition)]],

$$\theta_t = \theta_{t-1} - \eta \, \operatorname{sign}(g_t),$$

where $\eta$ is the step size and the sign acts on each coordinate of the gradient or of the stochastic gradient $g_t$. Every coordinate moves by the same distance $\eta$ whatever the size of its gradient, and a coordinate whose gradient keeps its sign over steps moves steadily in one direction.

> [!notation]
> - $\operatorname{sign}$ — the function that gives the sign of a number: $1$ above zero, $-1$ below it; applied to a vector it acts on each entry.

```quote
Taking the sign of a stochastic gradient without any further modification gives rise to Stochastic Sign Descent (ssd). On the other hand, Stochastic Variance-Adapted Gradient (svag), to be derived in §3.2, applies variance adaptation directly to the stochastic gradient instead of its sign.
```

## Remarks

- The source defines $\operatorname{sign}(0) = 1$ for its theoretical considerations, to avoid a separate zero case (Section 1.4).
- The update is the mirror-descent step of the negative absolute-value norm with step size $\eta$: it is steepest descent under the $\ell_\infty$ constraint on the step. The source itself motivates the method through the geometry of the stochastic quadratic problem of its Section 2, not through that constraint.
- [[Adam]] and the sign of its averaged gradient are close in the regime the source analyses: the two differ by the factor $\sqrt{1/(1+\hat\eta^2)}$, which the source finds empirically close to the optimal variance-adaptation factor for the sign.
- The source writes the step size as `α`.