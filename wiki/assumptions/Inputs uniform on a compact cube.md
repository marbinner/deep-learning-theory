---
type: assumption
summary: Each input is drawn independently and uniformly at random from one compact cube in the input space.
axis: data
source: "[[belkin2019reconciling]]"
locator: "Appendix A"
review: draft
---

Each input $x_i$ is drawn independently and uniformly at random from a compact cube $\mathcal{X} \subset \mathbb{R}^d$. The source notes that the same argument works for more general domains and distributions.

```quote
Suppose the training data $(x_{1},y_{1}),\dotsc,(x_{n},y_{n})$ are sampled independently by drawing $x_{i}$ uniformly from a compact domain in ${\mathbb{R}}^{d}$ [...]
```

## Remarks

- The source writes the cube as `\Omega`; here it is the input space $\mathcal{X}$.
- [[Inputs in the unit box]] is a different condition: it fixes the support of the inputs and says nothing about their distribution inside it.
- [[Inputs uniform on a compact manifold]] is the same kind of condition for a manifold instead of a cube. A cube is a manifold with corners, and the covering argument of the source uses the dimension $d$ of the cube.
