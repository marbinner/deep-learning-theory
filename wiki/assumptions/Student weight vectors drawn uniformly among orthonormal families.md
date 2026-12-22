---
type: assumption
summary: "The weight vectors of the student start as a uniformly random family of orthonormal vectors, that is, as the columns of a uniform draw from the Stiefel manifold."
axis: initialization
source: "[[benarous2025learning]]"
locator: "Theorem 2, Section 4"
review: draft
---

The matrix whose columns are the $m$ weight vectors is drawn uniformly from the matrices in $\mathbb{R}^{d \times m}$ with orthonormal columns, the Stiefel manifold. The width $m$ is at most $d$.

```quote
Suppose the student weights are initialized uniformly on the Stiefel manifold, and that the step size $\eta$ and fine-tuning sample size $N_{\mathrm{Ft}}$ satisfy
```

## Remarks

- A given unit vector has a squared projection of about $m/d$ on the space that the columns span. The start knows nothing about the teacher.
