---
type: assumption
summary: The signal is drawn uniformly from the sphere of radius root d, so its norm is root d and its direction is isotropic.
axis: target
source: "[[mondelli2019fundamental]]"
locator: "Section 3, Eq. (27)"
review: draft
---

The signal $\theta^\star \in \mathbb{R}^d$ is drawn uniformly at random from the sphere of radius $\sqrt{d}$. Its norm is $\sqrt{d}$, its direction is isotropic, and no direction of the input is favoured by the signal.

```quote
Let ${\bm{x}}\in{\mathbb{R}}^{d}$ be chosen uniformly at random on the $d$-dimensional real sphere with radius $\sqrt{d}$, i.e., $${\bm{x}}\sim {\rm Unif}(\sqrt{d}{\sf S}_{\mathbb{R}}^{d-1}).$$
```

## Remarks

- The source's signal `x` has norm $\sqrt{d}$ and its sensing vectors have variance $1/d$; this note uses the signal of the wiki with the same norm $\sqrt{d}$ and the inputs of [[Gaussian design for phase retrieval]], whose covariance is the identity. The two are the same model after rescaling the inputs by $\sqrt{d}$: the projection $x^\top \theta^\star/\sqrt{d}$ has the same distribution as the source's `A_i x`, and the labels are unchanged.
- The source says that the assumption that the signal is uniform on the sphere can be dropped for its upper bound, the spectral estimator, and keeps it for its information-theoretic lower bound (Section 1).
