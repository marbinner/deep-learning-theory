---
type: assumption
aliases: [Curvature bounds on the objective, Smooth objective with a lower curvature bound]
summary: The curvature of the training objective lies between an upper and a lower bound, one positive and the other possibly negative.
axis: objective
source: "[[rotaru2024exact]]"
locator: "Section 1.1, Definition 1.1"
review: draft
---

The training objective $\mathcal{L}$ has curvature bounded between two constants: for all $\theta, \theta'$ the two functions

$$\theta \mapsto \frac{U}{2} \lVert \theta \rVert^2 - \mathcal{L}(\theta) \qquad \text{and} \qquad \theta \mapsto \mathcal{L}(\theta) - \frac{C}{2} \lVert \theta \rVert^2$$

are both convex, with $U > 0$ and $C < U$. When $\mathcal{L}$ is twice continuously differentiable this says that every eigenvalue of its Hessian lies in $[C, U]$. The sign of the lower bound sorts the objectives into weakly convex for $C < 0$, convex at $C = 0$ and strongly convex for $C > 0$.

```quote
Let $L\in(0,\infty)$ and $\mu\in(-\infty,L)$. Then a function $f\colon\mathbb{R}^{d}\rightarrow\mathbb{R}$ belongs to the class of functions $\mathcal{F}_{\mu,L}$ if it has: [...] upper curvature $L$, i.e., $\tfrac{L}{2}\|\cdot\|^{2}-f$ is convex; [...] lower curvature $\mu$, i.e., $f-\tfrac{\mu}{2}\|\cdot\|^{2}$ is convex. [...] Depending on the sign of $\mu$, $f$ is categorized as: (i) weakly convex (or hypoconvex) for $\mu<0$, (ii) convex for $\mu=0$ or (iii) strongly convex for $\mu>0$.
```

> [!notation]
> - $U$ — the upper bound on the curvature of the objective: the constant of the Lipschitz gradient, equal to the largest magnitude of an eigenvalue of its Hessian.
> - $C$ — the lower bound on the curvature of the objective, negative when the objective is not convex.

## Remarks

- The source writes the objective `f`, the bounds `L` and `μ`, the step size `γ` and the ratio `κ` = `μ`/`L`. This wiki writes $\mathcal{L}$ and $\eta$, and declares $U$ and $C$ here: the source's `L` is the depth of a network in this wiki and its `μ` is written as a subscripted mean elsewhere, so the two curvature bounds take letters of their own. The `L` of the quote above is the source's upper bound.
- The ratio $C / U$ is the inverse condition number when $C \ge 0$ and has no letter of its own in this wiki, so a statement that uses it writes the ratio.
- A least squares objective has both bounds when the design matrix has full column rank, with $C$ and $U$ the smallest and the largest eigenvalue of $X^\top X$ up to the factor in front of the square; it is not strongly convex in the overparameterized regime that [[Linear regression]] studies.
- The two bounds are kept apart on purpose: a lower bound on the curvature that is not the opposite of the upper one gives a better bound on the step size and on the rate, and the standard smooth bound is the case with no lower bound at all ([[rotaru2024exact]], Remark 2.7).
- The condition bounds the curvature from above and below at once. [[Lipschitz gradient of the training objective]] is the same condition with $C = -U$, the class of functions whose gradient is Lipschitz; a result that assumes only the upper bound says so.
- A network objective is a sum of terms, one per example, and its Hessian has no global bounds; a result that uses this condition says whether the bounds are assumed everywhere or only along the trajectory.