---
type: assumption
summary: "The inputs are independent draws from the uniform distribution on a disk of radius two around the origin of the plane."
axis: data
source: "[[zhao2026rare]]"
locator: "Section 3"
review: draft
---

The inputs are independent draws from the uniform distribution on the disk $\{ x \in \mathbb{R}^2 : \lVert x \rVert \le 2 \}$.

```quote
The disk keeps the population geometry of Gaussian inputs while bounding sample gradients. [...] have $\mathbb{E}R^{2}=2$ and therefore the same population risk and GF equations; bounded inputs are used in the stochastic confinement argument.
```

## Remarks

For a bias-free ReLU network and labels that scale with the input, the population loss is the same as for standard Gaussian inputs in the plane.
