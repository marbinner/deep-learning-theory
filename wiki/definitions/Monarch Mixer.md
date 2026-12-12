---
type: definition
kind: object
family: token-mixer
summary: "A token mixer that mixes a sequence along its length and along its model dimension with order-2 Monarch matrices, products of block-diagonal matrices interleaved with permutations, at sub-quadratic cost."
axis: architecture
source: "[[fu2023monarch]]"
locator: "Section 3.1, Eq. (1); Section 3.2, Eqs. (2)-(3)"
mechanism: convolution
cost-in-length: other
review: draft
---

**Monarch Mixer** (M2) is a token mixer that mixes a sequence of embeddings first along the sequence axis and then along the model dimension, each time by order-2 Monarch matrices. A Monarch matrix of order $r$ is a product of $r$ block-diagonal matrices interleaved with permutations,

$$M = \left(\prod_{i=1}^{r} P_i D_i\right) P_0,$$

where each $P_i$ is a permutation related to the base-$\sqrt[r]{T}$ bit-reversal permutation, and each $D_i$ is block diagonal with blocks of size $s$; the paper sets $s = \sqrt[r]{T}$ for a $T \times T$ matrix, which is what makes the cost sub-quadratic. On an input sequence $Z \in \mathbb{R}^{T \times m}$ of $T$ embeddings of width $m$, the layer computes

$$\tilde Z = M_2 \left(K_1 \odot M_1 Z\right), \qquad Y^\top = M_4 \varphi\left(M_3 \tilde Z^\top\right),$$

where $M_1, M_2 \in \mathbb{R}^{T \times T}$ and $M_3, M_4 \in \mathbb{R}^{m \times m}$ are order-2 Monarch matrices, $K_1 \in \mathbb{R}^{T \times m}$ is a learned filter, $\varphi$ is an optional pointwise nonlinearity, and $\odot$ is the elementwise product. With $M_1$ the discrete Fourier transform and $M_2$ its inverse, the first line is a convolution with kernel $K_1$ in frequency space, which is the setting of the paper's BERT-style and vision models; the second line is a feed-forward layer whose dense matrices are replaced by Monarch matrices. At order two the layer costs $O(T^{3/2})$ in the sequence length and $O(m^{3/2})$ in the model dimension.

> [!notation]
> - $T$ — the length of the sequence that the layer mixes.
> - $Z$ — the input of the layer, a matrix in $\mathbb{R}^{T \times m}$ whose rows are the embeddings of the tokens; the source writes it `\mathbf{X}`.
> - $Y$ — the output of the layer, in $\mathbb{R}^{T \times m}$; the second line computes its transpose.
> - $\tilde Z$ — the sequence after the mixing along the sequence axis, in $\mathbb{R}^{T \times m}$; the source writes it `\tilde{\mathbf{X}}`.
> - $M$ — a Monarch matrix of the layer; $M_1, M_2 \in \mathbb{R}^{T \times T}$ act on the sequence axis and $M_3, M_4 \in \mathbb{R}^{m \times m}$ on the model dimension.
> - $r$ — the order of a Monarch matrix; the source writes it `p`.
> - $P_i$ — the $i$-th permutation of a Monarch matrix, related to the base-$\sqrt[r]{T}$ bit-reversal permutation.
> - $D_i$ — the $i$-th block-diagonal factor of a Monarch matrix, with blocks of size $s$.
> - $s$ — the block size of a Monarch factor, $\sqrt[r]{T}$.
> - $K_1$ — the learned filter of the sequence mixing, in $\mathbb{R}^{T \times m}$.

```quote
We describe how Monarch Mixer uses Monarch matrices and elementwise operations to construct sub-quadratic architectures (Figure 1 middle). We take a mixer view of model architectures, where each layer is a sequence of mixing operations across the sequence and the model dimension axes. Each layer takes as input a sequence of embeddings $\mathbf{X}\in\mathbb{R}^{N\times d}$, and outputs a sequence $\mathbf{Y}\in\mathbb{R}^{N\times d}$, where $N$ is the sequence length, and $d$ is the model dimension. For simplicity, we show the order-2 case here, though we can use higher-order blocks to scale to longer sequences and larger model dimensions. [...] M2 uses Monarch matrices to construct expressive architectures. For example, a convolutional block with a sparse MLP can be expressed as follows: [...] Mix along sequence axis: $$\mathbf{\tilde{X}}={\mathbf{M}}_{2}({\mathbf{K}}_{1}\odot{\mathbf{M}}_{1}\mathbf{X})$$ (2) [...] Mix along embedding axis: $$\mathbf{Y}^{\top}={\mathbf{M}}_{4}\sigma({\mathbf{M}}_{3}\mathbf{\tilde{X}}^{\top})$$ (3)
```

## Remarks

- **What the source writes.** The source writes the sequence length `N`, the model dimension `d`, the input and output `\mathbf{X}` and `\mathbf{Y}`, the intermediate `\tilde{\mathbf{X}}`, the four Monarch matrices `\mathbf{M}_1` to `\mathbf{M}_4`, the filter `\mathbf{K}_1`, the nonlinearity `\sigma` and the order `p`; this note writes them $T$, $m$, $Z$, $Y$, $\tilde Z$, $M_1$ to $M_4$, $K_1$, $\varphi$ and $r$, because `N`, `d`, `X` and `\sigma` have other meanings in this wiki.
- **The mechanism.** The paper introduces M2 as mixing with Monarch matrices in both axes (Section 3.2); its M2-BERT and M2-ViT models set $M_1$ and $M_2$ to the DFT and its inverse so that the sequence mixing is a bidirectional gated long convolution, and replace the dense matrices of the MLP with Monarch matrices (Sections 5.1 and 5.2), and M2-GPT uses the causal parameterization of Section 4. The entry records `mechanism: convolution` for that setting, the one the paper's models use; the causal parameterization keeps the same convolution with a causal filter.
- **The cost.** An order-2 Monarch matrix with block size $\sqrt{T}$ costs $O(T^{3/2})$ in the length of the sequence, and the same construction costs $O(m^{3/2})$ in the model dimension; the paper writes the general cost as $O(rT^{(r+1)/r})$ for order $r$, between $O(T\log T)$ at $r=\log T$ and $O(T^{3/2})$ at $r=2$ (Section 1 and Section 3.1). This is sub-quadratic but neither linear nor log-linear in the sequence length, so the entry records `cost-in-length: other`.
- **Left empty.** `state` is left out: the paper does not report what the layer keeps of the past when it generates, and says that M2 has not been optimized for inference (Section 7). `key-value-sharing` is left out too: the layer has no keys and no values, so the source states nothing that the property records.
- **What it is made of.** The layer is built from Monarch matrices, which are not an entry of the catalogue and have no family there, so `built-from` is left empty.
