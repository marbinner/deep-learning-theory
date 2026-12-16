---
type: assumption
summary: The feasible set of the online problem is closed and convex and has diameter at most D in the Euclidean norm.
axis: algorithm
source: "[[hazan2019introduction]]"
locator: "Section 2.1"
uses: ["[[Online convex optimization]]"]
implies: ["[[Closed convex feasible set]]", "[[Parameters in a bounded convex set]]"]
review: draft
---

The feasible set $\mathcal{C}$ of the online problem is a nonempty, closed, convex subset of $\mathbb{R}^p$ and has finite diameter $D$:

$$\lVert \theta - \theta' \rVert \le D \qquad \text{for all } \theta, \theta' \in \mathcal{C}.$$

Every iterate of the online algorithm is chosen from $\mathcal{C}$, and the algorithm starts from a point in $\mathcal{C}$.

```quote
Henceforth, let $\mathcal{K}\subseteq{\mathbb{R}}^{d}$ be a bounded convex and closed set in Euclidean space. We denote by $D$ an upper bound on the diameter of $\mathcal{K}$:

$$\forall\mathbf{x},\mathbf{y}\in\mathcal{K},\ \|\mathbf{x}-\mathbf{y}\|\leq D.$$
```

> [!notation]
> - $\mathcal{C}$ — the feasible set of the online problem.
> - $D$ — the diameter of the feasible set: an upper bound on the distance between any two of its points.

## Remarks

- The source writes the feasible set as `\mathcal{K}` and its points as `\mathbf{x}`, `\mathbf{y}`; this note writes $\mathcal{C}$ and $\theta,\theta'$, as in [[Online convex optimization]].
- Because every iterate is in a convex set of diameter $D$, the condition implies [[Parameters in a bounded convex set]] with the distance from the initial point bounded by $D$, and it implies [[Closed convex feasible set]].
- The diameter $D$ is a bound on the distance between two arbitrary points of the feasible set, not on the distance from the origin; the source calls it the diameter of `\mathcal{K}`.
