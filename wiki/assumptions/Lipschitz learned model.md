---
type: assumption
aliases: [Smooth learned model]
summary: The function that training returns is Lipschitz in its input.
axis: trajectory
source: "[[bahri2024explaining]]"
locator: "Section 2.2.1 and Theorems 2 and 3"
review: draft
---

The function $f$ that training returns is Lipschitz on the set that the inputs are drawn from.

```quote
If we assume that the learned model $f$ is sufficiently smooth, then the dependence of the loss on $D$ can be bounded in terms of the dimension of the data manifold $\mathcal{M}_{d}$.
```

## Remarks

- The condition is on what training returns and not on the setup: the Lipschitz constant of a network depends on its weights, and the architecture alone does not bound it.
- The bound of a result under this condition grows with the Lipschitz constant of the model. It gives a rate in a size that is varied only as far as that constant stays bounded while the size grows.
