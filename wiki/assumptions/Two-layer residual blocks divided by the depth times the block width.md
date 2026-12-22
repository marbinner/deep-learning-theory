---
type: assumption
summary: Each residual block adds the sum of its neurons divided by the depth times the block width, between a trainable input embedding and a trainable output embedding.
axis: architecture
source: "[[chaintron2026infinite]]"
locator: "Section 1.1, Eq. (1)"
review: draft
---

The network has $L$ residual blocks, and each block is a two-layer network with $m$ neurons that acts on a hidden state of dimension $D$:

$$h^{(0)}(x)=W_{\mathrm{in}}\,x,\qquad h^{(l)}(x)=h^{(l-1)}(x)+\frac{1}{Lm}\sum_{j=1}^{m}v_j^{(l)}\,\varphi\bigl((u_j^{(l)})^\top h^{(l-1)}(x)\bigr),\qquad f(x)=W_{\mathrm{out}}^\top\,h^{(L)}(x) .$$

All the weights are trained: the vectors $u_j^{(l)}$ and $v_j^{(l)}$ of each neuron and the two embeddings $W_{\mathrm{in}}$ and $W_{\mathrm{out}}$. The hidden states have Euclidean norm of order one, and the coordinates of $u_j^{(l)}$ and $v_j^{(l)}$ start with a standard deviation of order one.

> [!notation]
> - $h^{(l)}$ — the hidden state after block $l$, a vector with $D$ entries.
> - $D$ — the dimension of the hidden state of the residual network.
> - $u_j^{(l)}$ — the input weights of neuron $j$ of block $l$.
> - $v_j^{(l)}$ — the output weights of neuron $j$ of block $l$.
> - $W_{\mathrm{in}}$ — the input embedding, a matrix that maps the input to the first hidden state.
> - $W_{\mathrm{out}}$ — the output embedding, a matrix whose transpose reads the output from the last hidden state.

```quote
The shape of this architecture is specified by the depth $L$, the embedding dimension $D$, and the width $M$ of each residual block. The input and output embeddings are $\widehat{W}_{\mathrm{in}}\in\mathbb{R}^{D\times d_{\mathrm{in}}}$ and $\widehat{W}_{\mathrm{out}}\in\mathbb{R}^{D\times d_{\mathrm{out}}}$
```

## Remarks

- The source writes the block width as `M` and the activation as `ρ`, and calls the dimension `D` of the hidden state the embedding dimension.
- The activation never acts on the hidden state directly, only on its products with the vectors $u_j^{(l)}$. The source's second limit, in the dimension $D$, uses this.
- The factor $1/L$ is that of [[Inverse-depth scaling of residual blocks]]. That condition keeps the dimension of the state and of the parameters fixed as $L$ grows, takes a fixed input map and lets the block be any smooth map that vanishes at zero. Here the blocks have a fixed form and all sizes may grow, so neither condition contains the other.
- Attention and layer normalization are not in this class.
