---
type: assumption
aliases: [Pairwise distinct inputs, Distinct training inputs]
summary: The training inputs are pairwise distinct, so that the limiting neural tangent kernel matrix is strictly positive definite.
axis: data
source: "[[liu2022provable]]"
locator: "Section 3.2"
review: draft
---

The $n$ training inputs are pairwise distinct, $x_i \ne x_j$ for every pair $i \ne j$. This is what makes the limiting neural tangent kernel matrix $\bar{H}$ of the two-layer ReLU network strictly positive definite, so that its smallest eigenvalue and its condition number are positive and finite and the rates stated in terms of them are meaningful.

```quote
In addition, the above $\bar{\bm{H}}$ is strictly positive when the training dataset satisfies $\mathbf{x}_{i}\neq\mathbf{x}_{j}$ for all $i\neq j$ [16].
```

> [!notation]
> - $\bar{H}$ — the neural tangent kernel matrix at initialization, the limit of the kernel of the network of width $m$ as $m$ grows. The source writes `\bar{\bm{H}}`.

## Remarks

- The source states this condition where it computes the limiting neural tangent kernel matrix and notes that the matrix is strictly positive under it (Section 3.2); the main theorem then uses that matrix and its eigenvalues, so the condition is part of what the analysis needs.
- It is a condition on the data only: it says nothing about the labels or the target function.
