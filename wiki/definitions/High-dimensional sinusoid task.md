---
type: definition
kind: object
summary: A binary classification task on standard Gaussian inputs in dimension 100 whose label is the sign of a linear function plus a sinusoid of an orthogonal linear function.
axis: [data, target]
source: "[[nakkiran2019sgd]]"
locator: "Appendix B, Dataset description"
review: draft
---

The **high-dimensional sinusoid task** is a binary classification task on inputs drawn from a standard Gaussian distribution in dimension $100$. A direction is drawn uniformly from the unit sphere and a second direction is chosen orthogonal to it, and the label is the sign of the inner product of the input with the first direction plus the sine of its inner product with the second.

```quote
High-dimensional Sinusoid:
predict $y\vcentcolon=\mathrm{sign}(\langle w,x\rangle+\sin\langle w^{\prime},x\rangle)$ for standard Gaussian $x\in\mathbb{R}^{d}$ where $d=100$. The vector $w$ is also chosen uniformly from $S^{d-1}$ and $w^{\prime}$ is an orthogonal vector to the hyperplane.
```

## Remarks

The source reports that this task admits a linear classifier with accuracy about 80%.
