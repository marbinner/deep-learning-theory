---
type: assumption
summary: The mean of the weights of the hidden directions and the initial norm of the attention vectors are both below constants that do not depend on the token dimension.
axis: [data, initialization]
source: "[[sagitova2026specialization]]"
locator: "Proposition III.4"
review: draft
---

In the [[Token extraction with hidden sequence-dependent directions|token extraction task]], the norm $\lVert\mathbb E[a]\rVert_2$ of the mean of the weights $a$ of the hidden directions is small enough, and so is the norm $\sigma_0$ of the attention vectors at initialization. "Small enough" means below a constant that does not depend on the token dimension.

```quote
Assume that $||\mathbb{E}\theta||_{2}$ and $\eta$ are small enough, independently of $D$.
```

> [!notation]
> - $a$ — the weights of the hidden directions in one sequence.
> - $\sigma_0$ — the norm of an attention vector at the start.

## Remarks

- The condition keeps the heads close to their starting point until they separate, so that the loss can be expanded around zero overlaps. The source gives no value for the constants, and reports simulations in which the conclusion holds without the condition (Section III).
