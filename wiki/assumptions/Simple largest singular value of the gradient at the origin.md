---
type: assumption
summary: The gradient of the cost at the zero matrix has one largest singular value, strictly above the second.
axis: objective
source: "[[jacot2022saddle]]"
locator: "Theorem 2"
review: draft
---

The gradient of the cost $C$ at the zero matrix, $\nabla C(0)$, has a largest singular value $s_1$ of multiplicity one: it is strictly larger than the second singular value.

```quote
Assume that the largest singular value $s_{1}$ of the gradient of $C$ at the origin $\nabla C(0)\in\mathbb{R}^{n_{L}\times n_{0}}$ has multiplicity 1.
```

> [!notation]
> - $s_1$ — the largest singular value of the gradient of the cost at the zero matrix.
> - $C$ — the cost on the matrix that the network computes, a differentiable convex function.

## Remarks

- The source notes that with the squared error the gradient at the origin is proportional to the product of the label matrix and the design matrix, so the condition holds for generic inputs and labels ([[jacot2022saddle]], Section 5.1).
- The condition makes the escape direction unique up to a rotation of the hidden layers, which is what the statement about the first jump needs.
