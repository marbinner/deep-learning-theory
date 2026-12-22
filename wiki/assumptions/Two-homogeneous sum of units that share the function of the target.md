---
type: assumption
summary: "A two-layer network that sums, over its units, the function of the target applied to the direction of each weight vector, times the squared length of the vector."
axis: architecture
source: "[[ren2025emergence]]"
locator: "Eq. (2), Section 2.1"
models: ["[[Two-layer network]]"]
review: draft
---

The network has one trainable weight vector $w_j \in \mathbb{R}^d$ for each of its $m$ units and computes

$$f(x; \theta) = \sum_{j=1}^{m} \lVert w_j \rVert^2\, \varphi\!\left(\frac{w_j^\top x}{\lVert w_j \rVert}\right),$$

where $\varphi$ is the same function that the target applies to its directions. The squared length of a weight vector plays the part of the output weight, so that training the vectors trains both layers.

```quote
Note that this student network is parameterized to be $2$-homogeneous in each ${\bm{v}}_{k}$, i.e., the second-layer coefficients are coupled with the norm of the first-layer weights.
```

## Remarks

- The sum is not divided by the width. A unit along a direction of the target fits that part of it exactly when its squared length equals the weight of the direction.
- Units with a small length add little to the output, and a unit grows faster the larger it is. This lets training use as many units as there are directions to learn and leave the others near zero.
- [[Two-homogeneous network with an even activation of nonzero even Hermite coefficients]] has the same form, divided by the width, with an activation that has a part of degree two.
