---
type: assumption
summary: Every coordinate of the input is a Rademacher random variable, taking the values plus and minus one with equal probability.
axis: data
source: "[[young2026when]]"
locator: "Theorem 4"
models: ["[[Single-index models]]"]
review: draft
---

Every coordinate $x_i$ of the input is a Rademacher random variable: it takes the value $+1$ and $-1$ each with probability $1/2$, independently across coordinates. The law is symmetric and bounded, so it meets [[Bounded independent input coordinates]] and [[Symmetric input coordinates]], and its projection on any direction is a sum of $\pm 1$ terms.

```quote
Let $x$ be Rademacher, $w^{*}=e_{1}$, and let $\sigma$ be nondecreasing and convex with $\sup\sigma^{\prime}<\infty$ and $\sigma(1)>\sigma(-1)$.
```

## Remarks

- Rademacher inputs are the source's test case for failure on sparse targets: the projection on the one-coordinate target takes only the values $\pm 1$, both atoms of which can sit on the flat part of an activation whose derivative is concentrated in a bump.
- The law is symmetric, so a failure on it is not a failure of symmetry: it is the sparse target and the bump-concentrated activation that break the signal.
- The source's results on Rademacher inputs are for the one-coordinate target; whether they extend to other sparse targets under symmetric laws is the source's Conjecture 1.