---
type: assumption
summary: The feasible set of the online problem is nonempty, closed and convex, so the Euclidean projection onto it is well defined.
axis: algorithm
source: "[[orabona2019online]]"
locator: "Lemma 2.12 and Theorem 2.13"
uses: ["[[Online convex optimization]]"]
review: draft
---

The feasible set $\mathcal{C}$ of the online problem is a nonempty, closed, convex subset of $\mathbb{R}^p$. It need not be bounded. The condition is what makes the Euclidean projection onto $\mathcal{C}$ of a point outside it well defined.

```quote
Let $\mathcal{V}\subseteq\mathbb{R}^{d}$ a non-empty closed convex set and $\ell_{t}:\mathcal{V}\rightarrow\mathbb{R}$ a convex function differentiable in an open set that contains $\mathcal{V}$.
```

> [!notation]
> - $\mathcal{C}$ — the feasible set of the online problem.
> - $D$ — the diameter of the feasible set: an upper bound on the distance between any two of its points.

## Remarks

- The source writes the feasible set as `V` and the parameter space as $\mathbb{R}^d$; this note writes $\mathcal{C}$ and $\mathbb{R}^p$, as the wiki does for parameters, and keeps the definition of [[Online convex optimization]] in view.
- The assumption restricts the algorithm's allowed choices: every point it plays lies in $\mathcal{C}$. It says nothing about the losses other than that they are defined on $\mathcal{C}$.
- The bounded version is [[Bounded convex feasible set]], which implies this condition. The source states this condition in Lemma 2.12 without a bound on $\mathcal{C}$; Theorem 2.13 adds a diameter bound $D$.
