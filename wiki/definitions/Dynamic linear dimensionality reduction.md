---
type: definition
kind: procedure
summary: Samples parameter vectors along a training trajectory, centers them, and returns the top principal directions of the sampled points as an orthonormal basis of a low-dimensional subspace.
axis: algorithm
source: "[[li2023low]]"
locator: "Section 3.2"
review: draft
---

**Dynamic linear dimensionality reduction** (DLDR) samples parameter vectors along a training trajectory, centers the sampled vectors by their mean, and takes the leading principal directions of the centered samples, computed from a spectral decomposition of their Gram matrix, as an orthonormal basis of a subspace of chosen dimension. The subspace is then held fixed and training proceeds only along those directions.

```quote
The key issue of reducing the dimensionality is to find the low-dimensional subspace that approximately covers the parameter trajectory. Instead of handling the continuous trajectory, we practically use its discretization, i.e., discretely sampled points, to characterize the trajectory. [...] This is a standard PCA problem that can be solved by performing spectral decomposition on $WW^{\top}$. The eigenvectors corresponding to the largest $d$ eigenvalues are orthonormal bases, or equivalently, the independent variables that we want for learning.
```

## Remarks

- The paper calls the projected optimization P-SGD when the optimizer in the subspace is SGD; it trains from the original initialization rather than from the sampled trajectory (Section 3.3).
- The subspace is extracted from a trajectory produced during earlier training on the same dataset and architecture, so selecting it uses the training data and the run.
