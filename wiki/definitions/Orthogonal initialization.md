---
type: definition
kind: object
family: initialization
summary: The initialization in which each layer's weight matrix is drawn from the uniform distribution over scaled orthogonal matrices, so that every layer is a scalar times an orthogonal matrix.
axis: initialization
source: "[[pennington2017resurrecting]]"
locator: "Section 2.1"
review: draft
---

The weights of a layer are **orthogonally initialized** when each weight matrix $W^{(l)}$ is drawn from the uniform distribution over scaled orthogonal matrices of scale $\mathrm{w}^{(l)}$:

$$\bigl(W^{(l)}\bigr)^\top W^{(l)} = (\mathrm{w}^{(l)})^2\, I,$$

where $\mathrm{w}^{(l)}$ is the weight scale and $I$ is the identity of the layer's size. Every layer's matrix is then $\mathrm{w}^{(l)}$ times an orthogonal matrix, so it preserves the norm of every vector it multiplies, and the scale is set by $\mathrm{w}^{(l)}$ alone. The source takes this ensemble, or the ensemble of i.i.d. Gaussian entries of variance $(\mathrm{w}^{(l)})^2/m$, as the two random-matrix ensembles it computes the Jacobian spectrum over.

```quote
For the weights, we will consider two random matrix ensembles: (1) random Gaussian weights in which each [...] is drawn i.i.d from a Gaussian with variance $\sigma_{w}^{2}/N$, and (2) random orthogonal weights, drawn from a uniform distribution over scaled orthogonal matrices obeying $(\mathbf{W}^{l})^{T}\mathbf{W}^{l}=\sigma_{w}^{2}\,\mathbf{I}$.
```

> [!notation]
> - $\mathrm{w}$ — the scale of the layer's weights: the factor by which an orthogonally initialized matrix multiplies every vector; the square $\mathrm{w}^2$ is the variance of a Gaussian weight of the same scale before the factor $1/m$.

## Remarks

- The source writes the network with square weight matrices of width `N` and with the orthogonal condition written with the transpose on the left, `(W^l)^T W^l = sigma_w^2 I`; the wiki writes the same condition with the width `m` and the transpose on either side, which is the same for a square matrix. The source's `N` is the wiki's $m$, the width, and its `sigma_w` is this note's $\mathrm{w}^{(l)}$.
- The definition fixes the ensemble of the weight matrices. The biases are drawn separately: the source takes them i.i.d. Gaussian with standard deviation $b$ (the source's `sigma_b`), and they do not enter the derivative with respect to the input.
- An orthogonally initialized product of layers is again orthogonal up to the product of the scales, which is why the linear network of [[A deep linear network with orthogonal critical initialization has an orthogonal input-output Jacobian]] has an orthogonal Jacobian at every depth. The source calls the strategy of moving along the critical line towards small pre-activation variance "moving along the critical line in the $(\sigma_{w},\sigma_{b})$ plane towards the point $(1,0)$" (Section 2.5.2); the ensemble alone does not fix where on that line the initialization sits.
