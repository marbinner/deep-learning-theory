---
type: assumption
summary: The parameters of every iterate of the run lie in a known convex set, so the distance from any iterate to the initialization is bounded.
axis: algorithm
source: "[[alistarh2017qsgd]]"
locator: "Section 2, Theorem 2.1"
review: draft
---

The parameters of every iterate of the run lie in a known convex set $\mathcal{C} \subseteq \mathbb{R}^p$, and the whole set is within a bounded distance $D$ of the initialization:

$$D^2 = \sup_{\theta \in \mathcal{C}} \lVert \theta - \theta_0 \rVert^2 < \infty .$$

The source states no finite bound for the whole space: the supremum over $\mathbb{R}^p$ is infinite, so the condition is what keeps the bound finite. The condition lets a convergence bound be stated with the finite quantity $D$ in place of a distance that would otherwise grow with the run.

```quote
Let $\mathcal{X}\subseteq\R^{n}$ be convex, and let $f:\mathcal{X}\to\R$ be unknown, convex, and $L$-smooth.
Let $\bm{x}_{0}\in\mathcal{X}$ be given, and let $R^{2}=\sup_{x\in\mathcal{X}}\|\bm{x}-\bm{x}_{0}\|^{2}$.
```

> [!notation]
> - $\mathcal{C}$ — the convex set in which the parameters of the iterates lie.
> - $D$ — the bound on the distance from the initialization to the parameters: the supremum of the squared distance over the convex set, square-rooted.

## Remarks

- The source writes the set as `\mathcal{X}`, the parameters as `x` and its squared bound as `R^2`; this note writes $\mathcal{C}$, $\theta$ and $D$, as the [[Notation]] does, because the wiki reserves $\mathcal{X}$ for the input space and $R$ for the risk on its own.
- The condition restricts the algorithm: it says where the iterates live, not what the objective is. A result that assumes it bounds the distance of the iterates from the initialization by $D$, a constant of the setup, rather than letting the distance grow with the run.
- The source's Theorem 2.1 states the bound as a property of the set and the initialization.