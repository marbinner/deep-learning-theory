---
type: definition
kind: object
family: connection
summary: "A residual connection whose branch is multiplied by one learned scalar initialized to zero, so that every layer starts as the identity."
axis: architecture
source: "[[bachlechner2020rezero]]"
locator: "Section 3, Eq. (4)"
variant-of: "[[Residual connection]]"
topology: residual
streams: 1
mixing: learned
review: draft
---

A **ReZero** connection is a [[Residual connection]] whose branch is multiplied by one learned scalar, the **residual weight**, which is initialized to zero. With $h_l$ the signal entering layer $l$ and $F$ the transformation that the layer computes, layer $l$ computes

$$h_{l+1} = h_l + \alpha_l F(h_l),$$

where $\alpha_l$ is the residual weight of layer $l$ and $\alpha_l = 0$ at the start of training. At initialization each layer computes the identity, so the whole network does, and the input-output Jacobian is the identity matrix, whose singular values are all one. The residual weights are trained with the other parameters: the gradients of the parameters of $F$ vanish at the first step, because they are multiplied by $\alpha_l = 0$, while $\alpha_l$ itself receives a nonzero gradient, and the paper reports that the parameters of $F$ then move. In the Transformer experiments the connection replaces the layer normalization, and one residual weight is shared by the self-attention and the feed-forward sublayer of a layer.

```quote
We propose ReZero (residual with zero initialization), a simple change to the architecture of deep residual networks that facilitates dynamical isometry and enables the efficient training of extremely deep networks. Rather than propagating the signal through each of the non-trivial functions $F[{\cal W}_{i}]$ at initialization, we add a skip connection and rescale the function by $L$ learnable parameters $\alpha_{i}$ (which we call residual weights) that are initialized to zero. The signal now propagates according to

$$\boldsymbol{x}_{i+1}=\boldsymbol{x}_{i}+\alpha_{i}F[{\cal W}_{i}](\boldsymbol{x}_{i})\,.$$

At initialization the network represents the identity function and it trivially satisfies dynamical isometry.
```

> [!notation]
> - $h_l$ — the signal entering layer $l$; $h_1$ is the input.
> - $\alpha_l$ — the residual weight of layer $l$: the learned scalar that multiplies its branch, initialized to zero.

## Remarks

- The source writes the signal as `$\boldsymbol{x}_{i}$`, the layer as `$i$` and the residual weight as `$\alpha_{i}$`; here the signal is $h_l$ and the layer $l$, since $x_i$ is the $i$-th training input in this wiki.
- The source's Table 1 places ReZero beside the deep network, the residual network, and the residual network with pre- or post-normalization, as row 6.
- The paper states that ReZero alone is sufficient to train deep networks without normalization, and that the regularizing effect of batch normalization is complementary to it where it is kept (Section 2.2). In the Transformer experiments it replaces the layer normalization (Section 6.1).
- [[SkipInit]] is a concurrent and similar proposal, an alternative to batch normalization for residual networks in which a scalar multiplier is needed for convergence without it; the paper cites it and reports that it reaches a similar conclusion for that case (Section 2.3).
- The learned residual weights of a trained ReZero Transformer rise to a peak early in training and then fall to about $1/L$ on average, which the paper reports as support for initializing them at zero (Section 6.3, Figure 6).
