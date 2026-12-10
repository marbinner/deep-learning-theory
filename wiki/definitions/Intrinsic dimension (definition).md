---
type: definition
kind: quantity
summary: The dimension of the lowest-dimensional manifold on which a set of points lies, as opposed to the dimension of the space in which they are recorded.
source: "[[pope2021intrinsic]]"
locator: "Section 3"
review: draft
---

Let a set of points lie on or near a manifold inside the space $\mathbb{R}^d$ in which they are recorded. Its **intrinsic dimension** $d_{\mathrm{ID}}$ is the dimension of that manifold: the number of variables needed to describe the points, as opposed to the ambient dimension $d$ in which they are recorded.

```quote
Given a set of sample points $\mathcal{P}\subset\mathbb{R}^{N}$, it is common to assume that $\mathcal{P}$ lies on or near a low-dimensional manifold $\mathcal{M}\subseteq\mathbb{R}^{N}$ of intrinsic dimension $\dim(\mathcal{M})=d\ll N$. As a measure of the degrees of freedom in a dataset, as well as the information content, there is great interest in estimating the intrinsic dimension $d$.
```

> [!notation]
> - $d_{\mathrm{ID}}$ — the intrinsic dimension: the dimension of the manifold on which the points lie.

## Remarks

- The intrinsic dimension is not directly observed. It is estimated from a sample, by estimators that use the distances to nearest neighbours, such as the maximum-likelihood estimator of [[pope2021intrinsic]] and the TwoNN estimator of [[ansuini2019intrinsic]]; each estimator assumes a locally uniform density and returns a value that depends on its parameters.
- The source writes the intrinsic dimension as `d` and the ambient dimension as `N`. This wiki writes $d$ for the input dimension, so the intrinsic dimension is $d_{\mathrm{ID}}$ here.
- The definition is about a manifold on or near which the points lie. A set of points is finite, so the manifold is a model of the data and not something the sample determines: how well the model fits is the question that a test of the [[manifold hypothesis]] asks.
