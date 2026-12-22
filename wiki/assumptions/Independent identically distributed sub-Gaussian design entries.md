---
type: assumption
summary: "The entries of the data matrix are independent draws from one sub-Gaussian law with mean zero and variance one."
axis: data
source: "[[dandi2026rigorous]]"
locator: "Section 1.4, assumption (A1)"
implies: ["[[Independent design entries with all moments bounded]]", "[[Isotropic features with independent entries]]"]
review: draft
---

The entries of the data matrix are independent draws from one distribution with mean zero and variance one, whose tails are at most those of a Gaussian of constant variance. The constant does not depend on the dimension.

```quote
The entries of $X$ are sampled i.i.d. from a $\sigma/\sqrt{N}$-subgaussian measure with mean zero and variance $1/N$.
```

## Remarks

- The source divides the entries by the square root of the number of examples. This note states the condition for entries of variance one.
- Gaussian entries and random signs both meet it.
