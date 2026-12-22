---
type: assumption
summary: "After a fixed number of steps the weights are in a ball, of radius proportional to the square root of the dimension, on which the objective is strongly convex and in which gradient descent stays."
axis: trajectory
source: "[[bosch2026frozen]]"
locator: "Section 8, hypothesis (S) and Theorem 8.1"
review: draft
---

There are a fixed step $t_1$ and positive constants $r_1$ and $\mu$ for which two things hold with probability tending to one as the dimension grows. The training objective has a Hessian with all eigenvalues at least $\mu$ at every point within distance $r_1 \sqrt p$ of the weights at step $t_1$. The mean-field value of the gradient norm at step $t_1$, divided by $\sqrt p$, is below $\mu r_1$.

```quote
In words: around the iterate at step $T_{0}$, on a ball of normalised radius $\varrho$, the objective is $\mu$-strongly convex.
[...]
if this holds, and if at step $T_{0}$ the iterates move slowly compared with $\mu\varrho$, then gradient descent stays in the ball and converges there, at a rate that does not depend on $n$.
```

> [!notation]
> - $t_1$ — the step at which the run is in the strongly convex region, fixed as the dimension grows.
> - $r_1$ — the radius of the region divided by the square root of the number of weights.
> - $\mu$ — the lower bound on the eigenvalues of the Hessian in the region.

## Remarks

- This is an assumption on the run and not a consequence of the setup. Proposition 8.3 of the source gives a sufficient condition that can be read off the mean-field solution at the step $t_1$.
- The source checks that condition numerically in one example with a non-convex penalty. In a second example the runs look stable and the condition fails, and in a third the region seems to shrink with the dimension (Remark 8.4).
