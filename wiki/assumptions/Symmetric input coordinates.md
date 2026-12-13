---
type: assumption
summary: Every coordinate of the input has a symmetric law, so its third moment vanishes.
axis: data
source: "[[young2026when]]"
locator: "Theorem 2"
models: ["[[Single-index models]]"]
review: draft
---

Every coordinate of the input has a symmetric law, so that its third moment vanishes, $\kappa_{3}^{(i)} = \mathbb{E} x_i^3 = 0$ for every $i$. Symmetry is what makes the leading non-Gaussian term of the learning signal cancel: with it, the condition on the target weakens to a dimension-free one on its fourth-moment norm.

```quote
Let Assumptions 1 and 2 hold with symmetric components ($\kappa_{3}^{(i)}=0$). There is $c_{0}(\sigma,K,\delta_{\rho})>0$ such that if $\|w^{*}\|_{4}^{4}\leq c_{0}$, the conclusion of Theorem 1 holds, with no $B$-spread requirement and no assumption on $c_{1}^{*}$.
```

> [!notation]
> - $\kappa_{3}^{(i)}$ — the third moment of the $i$-th coordinate of the input, $\mathbb{E} x_i^3$; its vanishing says the coordinate law is symmetric.

## Remarks

- The condition is on the law of the coordinates, not on the target: the target may be sparse, as long as its fourth-moment norm is small enough.
- Rademacher inputs are symmetric, so a failure on them is not a failure of symmetry: it is the sparse target and the bump-concentrated activation that break the signal.
- The source's symbol for the third moment is `$\kappa_{3}^{(i)}$`, as in [[Bounded independent input coordinates]].