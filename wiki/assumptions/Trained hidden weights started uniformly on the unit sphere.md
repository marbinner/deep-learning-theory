---
type: assumption
summary: "The weight vectors of a fixed number of hidden units are independent uniform draws from the unit sphere, independent of the data and of the target, and are then trained."
axis: initialization
source: "[[montanari2026phase]]"
locator: "Section 1.1.1, Eqs. (4) and (5)"
review: draft
---

Each hidden unit starts at an independent uniform draw from the unit sphere in $\mathbb{R}^d$. The draws do not depend on the training sample or on the directions of the target. The number of hidden units is fixed as $d$ grows.

```quote
where $\mathcal{S}^{d-1}$ denotes the unit sphere in $d$ dimensions (a constant scaling of ${\bm{\theta}}_{j}$ can be absorbed in the activation function).
```
