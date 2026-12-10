---
type: assumption
summary: The inner product of the label vector with the network's outputs on the training inputs stays positive throughout training.
axis: trajectory
source: "[[shan2021theory]]"
locator: "Section 6"
review: draft
---

At every time $t > 0$, the labels and the network's outputs on the training inputs have a positive inner product, $y^\top f(t) > 0$, where $f(t) = (f(x_i; \theta_t))_{i \in [n]}$.

```quote
We also assume that $\forall t>0:$ $\bm{y}^{T}\bm{f}(t)>0$. These assumptions will be justified with simulations.
```

## Remarks

- This is a condition on the trajectory: it says that the network has not turned against the labels on the training sample, and the source justifies it with simulations rather than proving it.
- The condition is used to sign the growth rates of the kernel's blocks: with it, the readout block of the kernel grows in the direction of the labels faster than its average over directions.
- The source writes `\bm{f}(t)` for the vector of outputs on the training inputs.
