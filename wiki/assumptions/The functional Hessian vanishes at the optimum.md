---
type: assumption
summary: The functional Hessian of the training loss, its Hessian with respect to the model outputs, is zero at the optimum.
axis: objective
source: "[[singh2022phenomenology]]"
locator: "Section 4.2, Assumption A2"
review: draft
---

At the optimum, the Hessian of the training loss with respect to the model outputs is zero.

```quote
Assumption A2 .

The functional Hessian at the optimum ${{\boldsymbol{\theta}}^{\star}}$ is zero, i.e., ${\mathbf{H}_{f}^{S}}({{\boldsymbol{\theta}}^{\star}})=\bm{0}\,.$
```

## Remarks

- The source calls the Hessian of the loss with respect to the model outputs the functional Hessian, and distinguishes it from the outer-product part of the Hessian with respect to the parameters (Section 4.1).
- The source says A2 is known empirically to hold when networks are trained sufficiently, and that near interpolation the individual losses and their gradients are close to zero (Section 4.2, note on the assumptions).
