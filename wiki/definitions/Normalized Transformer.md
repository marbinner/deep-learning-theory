---
type: definition
kind: object
family: normalization
summary: "The normalized Transformer (nGPT): every embedding and attention and MLP matrix is normalized along its embedding dimension to unit norm, as is every hidden state; each block moves the state towards its own output by learnable eigen rates."
axis: architecture
source: "[[loshchilov2024normalized]]"
locator: "Section 2.2.2, Eqs. (10)-(11); Section 2.6"
normalizes-over: features
centres: false
learned-scale: false
learned-shift: false
batch-statistics: false
review: draft
---

A **normalized Transformer** (nGPT) is a decoder-only [[Transformers|transformer]] in which every vector that carries meaning lies on the unit sphere of $\mathbb{R}^m$: every input and output embedding and every attention and MLP weight matrix is normalized along its embedding dimension after each training step, so that the vectors that form the matrices lie on the unit sphere, and the hidden state $h_l \in \mathbb{R}^m$ entering layer $l$ is likewise unit norm, so the token stream travels on $\mathbb{S}^{m-1}$ and each layer contributes a displacement towards the output prediction. The baseline's normalization layers are removed. After a block proposes a new point $h_l^{(T)} = \operatorname{Norm}(T(h_l))$, with $T$ the attention or the MLP block and $\operatorname{Norm}$ dividing by the Euclidean norm, the state moves a fraction $\alpha$ of the way towards it and is renormalized,

$$h_{l+1} = \operatorname{Norm}\bigl(h_l + \alpha \,(h_l^{(T)} - h_l)\bigr),$$

where $\alpha \in \mathbb{R}^m$ is a learned vector of **eigen learning rates**, one per coordinate, that sets the size of the step; the attention and the MLP block of one layer have one $\alpha$ each. Because the dot products between unit vectors are cosine similarities, they lie in $[-1, 1]$: the logits are such dot products, as are the entries of the MLP's intermediate vectors, and each of these is followed by a learned per-coordinate rescaling that restores the range the nonlinearity needs. The queries and keys of each head may be normalized again before their dot product, as in [[QK-norm]]; the source marks this normalization optional, and reports that removing it saves about 12% of the time per step. A unit-norm state needs no normalization after the last layer.

```quote
where $\bm{\alpha_{\text{A}}}\in\mathbb{R}_{\geq 0}^{d_{\text{model}}}$ and $\bm{\alpha_{\text{M}}}\in\mathbb{R}_{\geq 0}^{d_{\text{model}}}$ are learnable parameters applied to the normalized outputs of the attention and MLP blocks ${\bm{h}}_{\text{A}}=\text{Norm}(\text{ATTN}({\bm{h}}))$ and ${\bm{h}}_{\text{M}}=\text{Norm}(\text{MLP}({\bm{h}}))$, respectively. The function $\text{Norm}({\bm{x}})$ normalizes any vector ${\bm{x}}$ to have unit norm, and, unlike RMSNorm or LayerNorm, does not introduce any element-wise scaling factors. [...] In contrast to the baseline Transformer, no additional normalization is required after the final layer, as the embeddings are already normalized by the proposed scheme.
```

> [!notation]
> - $h_l$ — the hidden state entering layer $l$: its embedding of the token at position $l$, of unit norm; $h_l^{(T)}$ is its normalized output under the block $T$, the point towards which the state moves.
> - $T$ — the transformation a block applies: the attention block or the MLP block of the layer.
> - $\operatorname{Norm}$ — the map that divides a vector by its Euclidean norm, so that its output has unit norm.
> - $\alpha$ — the eigen learning rates of one block: a learned vector of $m$ nonnegative entries, one per coordinate of the hidden state, that sets the size of the step. The source writes it $\alpha$, with subscripts A and M for the attention and the MLP block.

## Remarks

- The source names the eigen learning rates after the German word `eigen`, "own", for the internal structure of the transformer, and interprets them as the diagonal of a variable-metric matrix that approximates the inverse Hessian; the update is a linear interpolation between $h_l$ and $h_l^{(T)}$, which the source says approximates the spherical interpolation SLERP (Section 2.2.2, Eq. (6)-(8)).
- The normalization applies to the hidden state, to the embeddings and to every attention and MLP matrix, after each training step (the source notes it can also be applied during the forward pass); the queries and keys of each head may be normalized again before their dot product, with learned per-head scaling factors — the source marks this normalization optional, and its ablation reports that removing it reduces the training time per step by 12% — and the softmax scaling changes from $1/\sqrt{d_k}$ to $\sqrt{d_k}$ (Section 2.6; Section 2.3.2, Eqs. (15)-(16)).
- Each block is followed by a learned per-coordinate rescaling: the MLP rescales its two intermediate vectors, one of them by $\sqrt{m}$ to benefit from the nonlinearity of the [[SwiGLU|SiLU]] gate, and the logits are scaled element-wise so that the softmax is not confined to a temperature that unit-norm dot products alone would impose (Section 2.4.2, Eqs. (20)-(21); Section 2.1, Eq. (3); Appendix A.1).
- The source reports that nGPT reaches the validation loss that a baseline GPT reaches with 4 to 20 times more tokens, the factor growing with the context length, on OpenWebText with 0.5B and 1B parameter models (Section 3.1; Figures 1-2).
- The source writes the hidden state as `$h$`, the width as `$d_{\text{model}}$`, the normalization as `$\text{Norm}$` and the eigen learning rates as `$\alpha$`, with subscripts A and M for the attention and the MLP block; here they are $h_l$, $m$, $\operatorname{Norm}$ and $\alpha$. The source writes the entries of $\alpha$ as nonnegative, and reports that leaving them unconstrained gives the same results up to numerical difference (Appendix A.2).