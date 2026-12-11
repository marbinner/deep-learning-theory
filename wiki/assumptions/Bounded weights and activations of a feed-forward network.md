---
type: assumption
summary: A feed-forward network whose weights and inputs are bounded and whose activations have bounded first and second derivatives.
axis: architecture
source: "[[zhou2025vectors]]"
locator: "Section 2.3, Theorem 2"
about: ["[[Task arithmetic and model merging]]"]
review: draft
---

The model is a feed-forward network of depth $L$ whose weight matrices have bounded spectral norms and whose inputs are bounded, $\lVert x \rVert_2 \leq M_x$, and whose activation functions have bounded first and second derivatives.

```quote
Specifically, we consider feed-forward networks with bounded weights, bounded inputs, and activations with controlled first and second derivatives. Under these conditions, the error term $C$ can be explicitly bounded, as detailed in the following theorem.
```

> [!notation]
> - $M_x$ — the bound on the norm of the inputs.

## Remarks

- The source bounds the curvature term of [[Task arithmetic approximates multitask training up to a second-order term]] for networks that meet this condition; for [[Rectified linear activation|ReLU]] activations the Hessian term vanishes.
- The condition restricts the architecture only; the source does not report results for convolutional networks or transformers under it.