---
type: assumption
summary: "The data are a mixture of 25 two-dimensional spherical Gaussians on a regular 5-by-5 grid with variance 0.0025 in each coordinate."
axis: data
source: "[[lin2018pacgan]]"
locator: "Section 3, 2D-grid"
review: draft
---

The **twenty-five-Gaussian grid** is the data distribution used in the 2D-grid experiments: a mixture of 25 two-dimensional spherical Gaussian components whose means lie on the regular grid of spacing two and variance $0.0025$ in each coordinate.

```quote
The 2D-grid [63] is a mixture of 25 two-dimensional spherical Gaussians with means $(-4+2i,-4+2j)$ and variances $0.0025$ in each dimension for $i,j\in\{0,1,2,3,4\}$.
```

## Remarks

- The source writes the per-coordinate variance as `0.0025`; this note states the distribution without writing the grid's indexing letters, which the wiki reserves for other indices.
- Like the [[Eight Gaussians on a circle|2D-ring]], the grid has known modes, so the fraction of the 25 modes a generator recovers measures [[Mode collapse (definition)|mode collapse]] directly.
