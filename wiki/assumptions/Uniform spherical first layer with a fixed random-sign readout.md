---
type: assumption
summary: The first-layer weights are independent uniform draws on the unit sphere and the output weights are independent uniform signs that stay fixed.
axis: initialization
source: "[[arnaboldi2024repetita]]"
locator: "Assumption 2"
review: draft
---

The first-layer weights of the two-layer network are initialized independently and uniformly on the unit sphere,

$$w_{0,j} \overset{\mathrm{i.i.d.}}{\sim} \operatorname{Unif}(\mathbb{S}^{d-1}),$$

and the output weights are drawn independently and uniformly from the two signs,

$$a_{0,j} \overset{\mathrm{i.i.d.}}{\sim} \operatorname{Unif}(\{-1,1\}),$$

and remain fixed during training. Only the first-layer weights are trained.

```quote
For each $j\in[p]$, the initial first-layer weight $\mathbf{w}_{0,j}$ is initialized according to the uniform measure on the sphere:

$$\mathbf{w}_{0,j}\overset{i.i.d}{\sim}\operatorname{Unif}(\mathbb{S}^{d-1}).$$

The second-layer weights are drawn i.i.d in $\{-1,1\}$:

$$a_{0,j}\overset{i.i.d}{\sim}\operatorname{Unif}(\{-1,1\}).$$
```

> [!notation]
> - $a_{0,j}$ — the fixed output weight of unit $j$, a uniform sign.

## Remarks

- The source writes the number of hidden units as `p`; this note writes the width $m$ in prose and keeps $j$ as the unit index.
- This is the agnostic initialization of the source: no spectral warm start and no preconditioning of the weights. A uniform draw has correlation of order $d^{-1/2}$ with any fixed unit direction.
- The output weights are kept fixed, as in [[Fixed random output layer]], but here their signs are $\pm1$ while the first-layer weights are uniform on the sphere rather than Gaussian.
