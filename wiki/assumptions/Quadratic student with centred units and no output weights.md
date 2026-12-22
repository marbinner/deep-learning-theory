---
type: assumption
summary: "A two-layer network that sums the squares of the projections of the input on its weight vectors, each minus its mean, over the square root of the width, with no output weights to train."
axis: architecture
source: "[[benarous2025learning]]"
locator: "Eq. (2.2), Section 2.1"
models: ["[[Two-layer network]]"]
review: draft
---

The network has one trainable weight vector $w_j \in \mathbb{R}^d$ for each of its $m$ units and computes

$$f(x; \theta) = \frac{1}{\sqrt m} \sum_{j=1}^{m} \bigl( (w_j^\top x)^2 - \lVert w_j \rVert^2 \bigr).$$

```quote
Note that the norm subtraction ensures $\mathbb{E}_{\bm{x}}[\hat{y}(\bm{x},\bm{W})]=0$. [...] since our student does not have trainable second-layer, the norm component $\lVert\bm{w}_{j}\rVert_{2}^{2}$ allows the model to adapt to the target second-layer $\lambda_{j}$
```

## Remarks

- The output depends on the weights only through the matrix $\sum_j w_j w_j^\top$. A rotation of the units among themselves changes nothing, so what the network has learned about a direction is measured by the space that all weight vectors span, and not by single units.
- The network can represent sums of squares with positive weights. A teacher with a negative weight is outside it.
