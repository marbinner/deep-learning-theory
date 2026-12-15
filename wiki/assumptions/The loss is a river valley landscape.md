---
type: assumption
summary: "The training objective is a river valley landscape: its gradient everywhere on a one-dimensional river lies along the flattest direction of the Hessian, with a steep eigengap around the river and a river direction that turns slowly."
axis: objective
source: "[[wen2024river]]"
locator: "Assumption 1, Assumption 2, Definition 3.1"
review: draft
---

There is a one-dimensional manifold, the **river**, in a neighbourhood of the parameter space, such that at every point of the river the gradient of the objective lies along the minimal-eigenvector direction of the Hessian, the flattest direction; the directions orthogonal to it are the mountain directions. Around the river, in that neighbourhood: the objective is analytic; the operator norm of the Hessian is bounded by a constant; there is an eigengap, the second-smallest eigenvalue of the Hessian exceeding the sum of the eigengap curvature and four times the flat-direction bound while the smallest is below that bound; the river direction turns slowly, its gradient bounded by a small constant times the eigengap curvature over twice the gradient-norm bound, with the gradient norm between two positive bounds; the river is the only set of points whose gradient is flat; and the gradient flows starting from an open subset stay in the neighbourhood for a time bounded below. A loss satisfying these conditions is a **river valley landscape**.

```quote
We assume the existence of a “river”, which is a 1-dimensional manifold $\mathcal{M}$ such that any point $w\in\mathcal{M}$ has a gradient $\nabla L(w)$ that is in the same direction as the minimal eigenvector direction of the Hessian, $v_{d}\left(\nabla^{2}L(w)\right)$. [...] Existence of Eigengap. There exist constants $\gamma_{\mathrm{flat}},\gamma>0$, such that [...] Slow Spinning of $v_{d}$. There exist constants $\Delta>0,\kappa\in[0,0.01)$, such that [...] This means that the river direction $v_{d}$ changes slowly during optimization.
```

> [!notation]
> - $\gamma$ — the eigengap curvature: the scale of the curvature across the hillsides, separating the flat river direction from the steep ones.
> - $\gamma_{\max}$, $\gamma_{\mathrm{flat}}$ — the bound on the operator norm of the Hessian, and the bound on the curvature along the river.
> - $\Delta$, $\Delta_{\min}$ — the upper and lower bounds on the gradient norm near the river.
> - $\kappa$ — the small constant bounding how fast the river direction turns; the source treats it as a small dimensionless constant.
> - $v_{\min}$ — the minimal-eigenvector direction of the Hessian: the flattest direction. The source writes it `v_d`.
> - $T_{\max}$ — the time over which the gradient flows from the open subset stay in the neighbourhood of the river.

## Remarks

- The assumption is the setting in which [[wen2024river]] proves its theorems about the [[Warmup-stable-decay]] schedule; the source presents the landscape as a hypothesis that matches empirical observations and is verified on a bigram toy model, not as a property proved of real language-model losses.
- The quadratic loss $\gamma x_1^2/2 - x_2$ with $\kappa = 0$ is the source's own example: its river is the line $x_2 = 0$, the flat direction carrying the linear term; the source notes that a river valley landscape can also be more complex and non-convex (Definition 3.1).
- The theorems of [[wen2024river]] add the straight-river condition (Assumption 3: the river direction is a constant vector) and an SGD regularity condition (Assumption 4); these are not part of this note, which states the landscape condition itself.