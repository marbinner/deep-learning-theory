---
type: definition
kind: property
summary: Each machine's local objective is a convex function of the parameters.
axis: objective
source: "[[woodworth2020minibatch]]"
locator: "Section 2"
review: draft
---

Each machine's local objective $\mathcal{L}_m$ is convex in the parameters, in the sense that

$$\mathcal{L}_m(\theta') \ge \mathcal{L}_m(\theta) + \nabla_\theta \mathcal{L}_m(\theta)^\top (\theta' - \theta) \qquad \text{for all } \theta, \theta' \text{ and every } m ,$$

and no machine's objective has to be strongly convex. The average $\mathcal{L}$ is then convex too. The condition says nothing about how far the objectives are from each other, which is a separate condition on the data.

```quote
We also consider guarantees for weakly convex objectives that just rely on each local objective $F_{m}$ being convex (not necessarily strongly), as well as a bound on the norm of the optimum $\|x^{*}\|\leq B$, besides the smoothness, homogeneity bound, and variance as discussed above.
```

## Remarks

- The source writes the parameters as `x`, the local objectives as `F_m` and the bound on the minimizer as `B`; the wiki writes $\theta$, $\mathcal{L}_m$, and states the bound on the minimizer in the results that use it, because $B$ is the batch size here.
- The condition is on the objective; whether the local objectives are alike is a condition on the data, and the source states the two separately.
