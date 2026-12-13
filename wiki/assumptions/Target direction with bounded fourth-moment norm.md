---
type: assumption
summary: The fourth-moment norm of the target direction is bounded by a constant, so the direction is not concentrated on few coordinates.
axis: target
source: "[[young2026when]]"
locator: "Theorem 2"
models: ["[[Single-index models]]"]
review: draft
---

The direction $v_\star$ of the target satisfies $\lVert v_\star \rVert_4^4 \le c_0$ for a constant $c_0$ that does not grow with the dimension: the direction is not concentrated on few coordinates, though it need not be spread coordinate by coordinate. The source calls such a direction $\ell_4$-incoherent.

```quote
There is $c_{0}(\sigma,K,\delta_{\rho})>0$ such that if $\|w^{*}\|_{4}^{4}\leq c_{0}$, the conclusion of Theorem 1 holds, with no $B$-spread requirement and no assumption on $c_{1}^{*}$.
```

> [!notation]
> - $v_\star$ — the direction of the target: the unit vector whose projection on the input the labels depend on. The source writes it `w^*`.
> - $c_0$ — the threshold on the fourth-moment norm of the target direction: the bound below which the learning signal stays negative along the whole trajectory.

## Remarks

- The condition is dimension-free: any target equidistributed over $k \ge 1/c_0$ coordinates qualifies, for a constant $k$ independent of the dimension. A target concentrated on a vanishing number of coordinates can fail, so the condition cannot be dropped for the class of activations of the source's Assumption 2.
- Under symmetric input laws this replaces the spread condition of [[Spread target direction]]; the two are not comparable in general, since a spread direction is $\ell_4$-incoherent but an $\ell_4$-incoherent direction need not be spread.
- The source writes the direction `w^*` and the bound `c_0`; this note writes $v_\star$ and $c_0`.