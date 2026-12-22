---
type: definition
kind: object
axis: architecture
summary: An attention-only transformer on orthonormal centred embeddings in which the trained parameters are one key-query matrix per head and the final linear map, while the value maps are fixed and write into separate subspaces.
source: "[[musat2026invariant]]"
locator: "Section 3.1, Assumptions 4 to 6 in Appendix A.1"
architectures: ["[[Transformers]]"]
uses: ["[[Attention-only transformer]]"]
review: draft
---

The network is an [[Attention-only transformer|attention-only transformer]] with $L$ layers and $J$ heads in each layer, causal softmax attention, a residual connection around each layer, and a final linear map $W^{\mathrm{out}}$ whose output is compared with the embeddings of the vocabulary. The parameterization is simplified in three ways.

- **Embeddings.** The embeddings of the common tokens and the basis vectors of the sinusoidal position embeddings are orthogonal to each other, the token embeddings have equal norm, and their mean is zero.
- **One matrix per head for matching.** Head $h$ of layer $l$ scores positions with one trained matrix $A^{(l,h)}\in\mathbb R^{d\times d}$, which stands for the product of its query and key matrices.
- **Fixed value maps.** The product $V^{(l,h)}$ of the output and value matrices of a head is not trained. It copies its input, without distortion, into a subspace that is orthogonal to everything already in the residual stream and to the subspaces of the other heads of the layer.

```quote
Queries and keys enter the loss only through the merged product [...] which we treat as the learnable attention parameter of head [...] Each output–value map [...] is a fixed isometry onto a write subspace that is orthogonal to the residual stream entering layer $\ell$ and to the write subspaces of the other heads
```

> [!notation]
> - $J$ — the number of heads in a layer.
> - $h$ — the index of a head in its layer.
> - $A^{(l,h)}$ — the merged key-query matrix of head $h$ in layer $l$.
> - $V^{(l,h)}$ — the fixed value map of head $h$ in layer $l$.

## Remarks

- The width has to be large enough for the orthogonal copies: each layer multiplies the number of copies by $J+1$.
- Without centred embeddings the statements about this network hold only approximately (Assumption 4 of the source).
