---
type: assumption
summary: At initialization, the columns of the matrix of function Jacobians on the training sample are independent sub-Gaussian random vectors.
axis: initialization
source: "[[singh2022phenomenology]]"
locator: "Section 4.2, Assumption A4"
review: draft
---

At initialization, the columns of the Jacobian matrix of the model outputs on the training sample are independent sub-Gaussian random vectors.

```quote
Assumption A4 .

The columns of ${\bf Z}_{S}({\boldsymbol{\theta}}^{0})$ are sub-Gaussian independent random vectors at initialization ${\boldsymbol{\theta}}^{0}$.
```

## Remarks

- The source's matrix of function Jacobians collects the gradients of the model outputs with respect to the parameters over the training sample (Section 4.1). The condition is required only at initialization.
