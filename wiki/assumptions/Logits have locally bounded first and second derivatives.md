---
type: assumption
summary: The network's output logits are twice continuously differentiable in the parameters and their first and second derivatives are locally bounded.
axis: architecture
source: "[[liu2026glitching]]"
locator: "Theorem A.1 and Section C.4"
review: draft
---

For every fixed input the network's output logits, as a function of the parameters, are twice continuously differentiable near the convergence region, and their first and second derivatives with respect to the parameters are locally bounded.

```quote
provided that the derivatives of the network are locally bounded.
```

## Remarks

- The proof of [[The largest Hessian eigenvalue vanishes at interpolation under cross-entropy loss]] uses that the Jacobian of the logits is bounded in the local convergence region and that the second derivatives of the logits are locally bounded (Section C.4).
