---
type: result
kind: theorem
summary: In dual deep ReLU networks trained by a contrastive loss, the update of every layer is by a positive semi-definite covariance operator of the augmentation-averaged connection, in the large-batch limit.
rigor: proved
provenance: published
source: "[[tian2021understanding]]"
locator: "Theorem 3"
assumes: ["[[Dual deep ReLU network trained by a contrastive loss]]", "[[Gradient descent (definition)]]"]
independent-of: ["target", "data", "initialization", "objective", "regime"]
about: ["[[Contrastive learning theory]]"]
review: draft
---

In a dual deep ReLU network trained on a contrastive loss, the update of the weight matrix $W^{(l)}$ of every layer, in the large-batch limit, is by a positive semi-definite operator of the network's own weights:

$$\mathrm{vec}\bigl(\Delta W^{(l)}\bigr) = \mathrm{OP}^{(l)}\, \mathrm{vec}\bigl(W^{(l)}\bigr), \qquad \mathrm{OP}^{(l)} = \mathbb{V}_x\bigl[\bar{\mathrm{cn}}^{(l)}(x)\bigr],$$

where $\bar{\mathrm{cn}}^{(l)}(x)$ is the connection $\mathrm{cn}^{(l)}(x)$ averaged over the augmentation distribution conditioned on $x$, and $\mathbb{V}_x$ is the covariance across data points. The operator is positive semi-definite and changes with the weights, so at every time the weight matrix is amplified most along the operator's largest eigenmodes.

> [!notation]
> - $\Delta W^{(l)}$ — the change of the weight matrix of layer $l$ in one update.
> - $\mathrm{cn}^{(l)}(x)$ — the connection of layer $l$ at $x$: the Kronecker product of the bottom-up feature vector of layer $l-1$ with the transpose of the top-down Jacobian of the output with respect to the pre-activation of layer $l$ (Definition 1 of the source).
> - $\bar{\mathrm{cn}}^{(l)}(x)$ — the connection averaged over the augmentation distribution conditioned on $x$.
> - $\mathrm{OP}^{(l)}$ — the covariance operator of layer $l$: the covariance across data points of the augmentation-averaged connection.
> - $\mathrm{vec}$ — the operator that stacks the columns of a matrix into one column.
> - $\mathbb{V}_x$ — the covariance across data points $x$ drawn from the data distribution.

```quote
With large batch limit, $W_{l}$’s update under $L_{\mathrm{simp}}{}$ is $W_{l}(t+1)=W_{l}(t)+\alpha\Delta W_{l}(t)$ ($\alpha$ is the learning rate), where [...] Here $\mathrm{OP}_{l}^{\mathrm{simp}}(\mathcal{W})\!\!:=\!\!\mathbb{V}_{{\bm{x}}\sim p(\cdot)}[\bar{K}_{l}({\bm{x}};\mathcal{W})]\in\mathbb{R}^{n_{l}n_{l-1}\times n_{l}n_{l-1}}$ is the covariance operator for $L_{\mathrm{simp}}{}$, $\bar{K}_{l}({\bm{x}};\mathcal{W}):=\mathbb{E}_{{\bm{x}}^{\prime}\sim p_{\mathrm{aug}}(\cdot|{\bm{x}})}\left[K_{l}({\bm{x}}^{\prime};\mathcal{W})\right]$ is the expected connection under the augmentation distribution, conditioned on datapoint ${\bm{x}}$.
```

## Remarks

- The source states the theorem for the simple contrastive loss, the difference of the squared distance between the outputs of a positive pair and that of a negative pair; for the triplet and InfoNCE losses (Theorem 4 of the source) the operator has the same form, a weighted covariance of the difference of two augmentation-averaged connections, plus a residue term that is zero for the simple loss and that the source expects to shrink during training without proving it.
- The theorem holds at every layer of an arbitrarily deep ReLU network and for arbitrary data and augmentation distributions; what it says about which features are learned depends on the data, which the source studies under a hierarchical latent tree model.
- The source contrasts the operator with the neural tangent kernel: it is defined per layer, is positive semi-definite at every time but changes during training, and is tied to the augmentation distribution, while the kernel is defined on the sample space and does not involve augmentation.
- The source writes the layer weight as `W_{l}`, the connection as `K_{l}`, the augmentation-averaged connection as `\bar{K}_{l}`, the operator as `\mathrm{OP}_{l}` and all the weights of one network as `\mathcal{W}`; this wiki writes the connection as $\mathrm{cn}^{(l)}$ and the augmentation-averaged connection as $\bar{\mathrm{cn}}^{(l)}$, because $K$ is reserved for a kernel throughout the wiki, and writes the weight as $W^{(l)}$ and the operator as $\mathrm{OP}^{(l)}$, following the wiki's notation, and drops the explicit dependence on `\mathcal{W}`.
- The source proves it in Appendix A of its paper, from the gradient of the squared distance between the outputs of the two networks (Theorem 1) and the property shared by the three losses that the derivative with respect to the positive distance is positive, that with respect to the negative distances is negative, and that the two sum to zero (Theorem 2).