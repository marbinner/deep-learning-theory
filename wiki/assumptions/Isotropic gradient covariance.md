---
type: assumption
summary: The covariance of the per-example gradient over the training sample is a constant times the identity.
axis: data
source: "[[jastrzebski2018three]]"
locator: "Section 2.3"
review: draft
---

The covariance $\Gamma$ of the per-example gradient over the training sample is isotropic: it is a constant $\sigma^{2}$ times the identity matrix $I$,

$$\Gamma = \sigma^{2} I ,$$

with $\sigma$ the same at every point of parameter space.

> [!notation]
> - $\Gamma$ — the covariance of the per-example gradient over the training sample.

```quote
While these assumptions are too restrictive for the analysis to be directly transferable to the practical training of DNNs, the resulting investigations are mathematically interesting and provide further evidence that the learning rate to batch size ratio is theoretically important in SGD. Let us now assume the individual gradient covariance to be isotropic, that is [...]
```

## Remarks

- The paper calls this assumption too restrictive to transfer directly to practical training, and uses it to obtain a closed form rather than to describe a real network.
- Isotropic noise makes the stationary distribution depend on the loss only through its value at each point, so the width of a minimum enters through the volume of its basin rather than through the directions of the curvature.
