---
type: assumption
summary: "The pairs of a planted weight and an initial weight are independent draws from one sub-Gaussian law, and are independent of the data matrix."
axis: [initialization, target]
source: "[[dandi2026rigorous]]"
locator: "Section 1.4, assumption (A2)"
implies: ["[[Coordinates of the start and of the teacher with a joint limiting law]]"]
review: draft
---

For each input coordinate, the planted weight and the initial weight are drawn together from one sub-Gaussian law on the plane. The draws for different coordinates are independent, and all are independent of the data matrix. The two weights of one coordinate may depend on each other, so the start may be correlated with the planted vector.

```quote
The entries of $\bm{v}^{0},\bm{\theta}\in\mathbb{R}^{d}$ are i.i.d. $(\theta_{j},v^{0}_{j})\sim\nu_{0}$ and independent of $X$, where $\nu_{0}$ is $\sigma$-subgaussian.
```
