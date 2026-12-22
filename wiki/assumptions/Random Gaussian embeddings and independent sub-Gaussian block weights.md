---
type: assumption
summary: The embeddings of a residual network start as Gaussian matrices of entry variance one over the hidden dimension, and the weights inside the blocks start independent, centred and sub-Gaussian with variance of order one.
axis: initialization
source: "[[chaintron2026infinite]]"
locator: "Section 3.1, Eqs. (32) and (33); Section 3.2"
implies: ["[[Independent sub-Gaussian block weights with any bounded embeddings]]"]
review: draft
---

The weights of a [[Two-layer residual blocks divided by the depth times the block width|residual network with two-layer blocks]] and hidden dimension $D$ start as follows.

- The input embedding is $D^{-1/2}G_{\mathrm{in}}$ and the output embedding is $D^{-1/2}G_{\mathrm{out}}Q^{1/2}$. The entries of $G_{\mathrm{in}}$ and $G_{\mathrm{out}}$ are independent standard normal variables, and $Q$ is a fixed positive semi-definite matrix on the space of the outputs whose trace is bounded. The embedded inputs and the output embedding are clipped to a fixed norm.
- The input weights and the output weights of the neurons are $\sigma_u$ and $\sigma_v$ times vectors with independent coordinates of mean zero, variance one and bounded sub-Gaussian norm. They are independent across neurons and blocks and independent of the embeddings. If they are not Gaussian, the activation also has four continuous derivatives, each of them bounded.

> [!notation]
> - $G_{\mathrm{in}}$ — the Gaussian matrix of the input embedding, with $D$ rows and one column for each input coordinate.
> - $G_{\mathrm{out}}$ — the Gaussian matrix of the output embedding, with $D$ rows and one column for each output coordinate.
> - $Q$ — the covariance of the rows of the output embedding, up to the factor $1/D$, a choice made at initialization.

```quote
For the initialization of internal weights, we take $\widehat{a}_{0}^{j,\ell}=\sigma_{a}\xi^{a,j,\ell}$ in $\mathbb{R}^{D}$, for $a\in\{u,v\}$ where $\xi^{a,j,\ell}$ are independent, centered, have variance one, and have sub-Gaussian norm at most $B$ (each neuron and layer uses a copy of the same product law). They are independent of the initial random embeddings given by (33) .
```

## Remarks

- The clipping only makes the bounds hold always and not just with high probability; the source applies it at initialization alone.
- The bounded trace of $Q$ is what makes the source's bounds independent of the number of outputs.
