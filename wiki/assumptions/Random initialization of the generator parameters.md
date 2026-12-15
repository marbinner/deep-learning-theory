---
type: assumption
summary: The parameters of the generator are drawn at random before fitting and are not pretrained.
axis: initialization
source: "[[ulyanov2020deep]]"
locator: "Section 2, Eq. (2)"
review: draft
---

The parameters of the generator start from a **random initialization** $\theta_0$ before the data term is minimized, and the generator is not pretrained on any images.

```quote
The (local) minimizer $\theta^{*}$ is obtained using an optimizer such as gradient descent, starting from a random initialization of the parameters $\theta$ (see fig. 2). Hence, the only empirical information available to the restoration process is the noisy image $x_{0}$.
```

## Remarks

- The source does not specify the distribution of the initialization in the main text beyond calling it random; the experiments use PyTorch (Section 4).
- The fixed input tensor of the generator is also random unless the meshgrid input is used (Section 4).
