---
type: definition
kind: object
summary: The subspaces P* and A* of target directions that carry no linear correlation with any polynomial or analytic transform of a multi-index target.
axis: [data, target]
source: "[[dandi2024benefits]]"
locator: "Definition 3.1"
models: ["[[Multi-index models]]"]
review: draft
---

Let $f^\star(x) = g(Ux)$ be a [[Multi-index model (definition)|multi-index target]] on standard Gaussian inputs, with index subspace $\mathcal{U}$. A direction $v^\star \in \mathcal{U}$ belongs to the subspace $P^\star$ when, for every real polynomial $F$,

$$\mathbb{E}\bigl[F(f^\star(x))\,\langle v^\star, x\rangle\bigr] = 0 .$$

It belongs to $A^\star$ when the same expectation vanishes for every real-valued analytic function $F$. Both are linear subspaces of $\mathcal{U}$.

```quote
We define $P^{\star}$ as the subspace of directions $\mathbf{v}^{\star}\in U^{\star}$ such that for any polynomial $F:\mathbb{R}\rightarrow\mathbb{R}$ with coefficients in $\mathbb{R}$, the following condition is satisfied:

$$\mathbb{E}_{\mathbf{z}}\left[F(f^{\star}(\mathbf{z}))\langle\mathbf{v}^{\star},\mathbf{z}\rangle\right]=0,$$

(6)

Similarly, we denote by $A^{\star}$, the subspace of directions where the above condition is satisfied for all real-valued analytic functions $F$.
```

> [!notation]
> - $P^\star$ — the subspace of target directions invisible to every polynomial transform of the target.
> - $A^\star$ — the subspace of target directions invisible to every analytic transform of the target.
> - $v^\star$ — a direction in the index subspace of the target.
> - $F$ — a real-valued function of the target, a polynomial for $P^\star$ and analytic for $A^\star$.

## Remarks

- The source writes the input as `z` and the index weights as `W*` with rows of norm $\sqrt d$; this note writes the input $x$, as the wiki does, and absorbs the scaling into the link so that the target is a multi-index model with orthonormal rows.
- Directions outside $P^\star$ can be recovered by a finite number of gradient steps that reuse the batch; directions in $A^\star$ remain invisible in any finite number of such steps ([[dandi2024benefits]], Theorem 3.2).
