---
type: assumption
summary: "The weight vectors of a two-layer network start as independent draws from one distribution that no rotation of the input space changes and whose tails are at most Gaussian."
axis: initialization
source: "[[arnaboldi2023highdimensional]]"
locator: "Assumption A3, Section 3.4"
implies: ["[[Independent initial neurons]]"]
review: draft
---

The weight vectors $w_1, \dots, w_m$ start as independent draws from one distribution on $\mathbb{R}^d$. The distribution is unchanged by every orthogonal map, and it is sub-Gaussian with a constant of order $1/d$ for the square of the scale.

```quote
The initial vectors $(\bm{w}_{1},\dots,\bm{w}_{p})$ are drawn i.i.d from an orthogonally invariant and $\nicefrac{{K^{2}}}{{d}}$-subgaussian distribution $\mu_{0}$, for some constant $K>0$.
```

## Remarks

- The printed scale fits inputs of variance one. With inputs of variance $1/d$, which the source uses, what a unit receives at the start would have a variance of order $1/d$ only. Its own example of a start has coordinates whose variance does not depend on $d$ (Section 3.2).
- Independent Gaussian vectors with variance $1/d$ in each coordinate are the standard example.
- The invariance is kept by training in the directions that the target does not depend on. This is what allows a description of each unit by few numbers.
