---
type: assumption
summary: A two-layer ReLU network of unbounded width in the NTK parameterization, trained by gradient flow on the squared loss.
source: "[[xu2021how]]"
locator: "Definition 2 and Section 3"
assumes: ["[[Two-layer ReLU network (definition)]]", "[[NTK parameterization]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Width to infinity with the sample size fixed]]"]
models: ["[[Two-layer network]]"]
review: draft
---

The results on feedforward networks in [[xu2021how]] share this setup:

- the model is a [[Two-layer ReLU network (definition)|two-layer ReLU network]], in the [[NTK parameterization]];
- its width grows without bound while the sample size stays fixed;
- it is trained on the [[Squared loss]] by [[Gradient flow (definition)|gradient flow]], which is gradient descent with infinitesimal steps.

```quote
A neural network trained in the NTK regime is infinitely wide, randomly initialized with certain scaling, and trained by GD with infinitesimal steps.
```

## Remarks

- The source's definition of the regime is informal and names infinite width, the scaling of the initialization and infinitesimal steps; the squared loss and the two-layer architecture are the ones its theorems are stated for (Theorems 1 and 2).
- The source's "certain scaling" of the initialization is the one under which the tangent kernel converges as the width grows (Appendix A); it is the scaling this wiki calls the [[NTK parameterization]].
- The condition is not [[Two-layer ReLU network in the lazy regime]], which is a large but finite width from a different source and requires a small constant learning rate.
- The width limit is the one of [[Width to infinity with the sample size fixed]]: the sample size is fixed while the width grows, so the network is in the kernel regime at every sample size. The width limit is taken first; [[A ReLU network extrapolates a linear target when the training support meets every ray]] then takes the sample size to infinity at that infinite width, so the two limits are taken in that order.
