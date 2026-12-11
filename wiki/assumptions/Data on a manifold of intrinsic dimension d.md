---
type: assumption
summary: The data lie on a manifold whose intrinsic dimension is much smaller than the dimension of the space in which they are recorded, and that dimension is a property of the dataset and the task.
axis: data
source: "[[sharma2020neural]]"
locator: "Sections 1.2 and 2.2"
review: draft
---

The inputs of a task lie on a data manifold of [[Intrinsic dimension (definition)|intrinsic dimension]] $d_{\mathrm{ID}}$ that is much smaller than the ambient dimension. The dimension is a property of the dataset and the task together, not of the inputs alone, and it may depend on the model that learns it.

```quote
We emphasize that the data manifold is a feature of both the dataset and the task or loss function that has been optimized. [...] We can explain the observed scaling relations for NNs by applying our toy theory while replacing the ambient dimension of the dataset with the intrinsic dimension of the data manifold.
```

## Remarks

- The source writes the intrinsic dimension as `d`; this wiki writes $d_{\mathrm{ID}}$, since $d$ is the input dimension.
- The intrinsic dimension is not observed. The source estimates it from nearest-neighbour distances between activation vectors, and says that the estimate is accurate for $d_{\mathrm{ID}} \lesssim 20$ and tends to underestimate larger dimensions (Section 2.3 and Appendix C).
- This is not a condition on the distribution on the manifold: [[Inputs uniform on a compact manifold]] fixes one such distribution, and this one leaves it open.
