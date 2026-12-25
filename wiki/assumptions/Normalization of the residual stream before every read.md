---
type: assumption
summary: "Every block of the transformer and its output layer read the residual stream only through a normalization that ignores its scale. All that is added to the stream is linear in trained weights, and the output layer has its own matrix."
axis: architecture
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-25"
about: ["[[Normalization layers]]", "[[Transformers]]"]
uses: ["[[Residual stream]]"]
review: draft
---

A transformer with a [[Residual stream|residual stream]] in which

- every attention layer, every feed-forward block and the output layer reads the stream at each token position only through a normalization $N$ with $N(sz)=N(z)$ for all $s>0$ and all vectors $z$ that it can normalize, and
- the stream starts as the token embedding, with or without a trained position embedding that is added, and each block adds to it an output matrix times what the block computed, with or without a bias.

The output layer has a matrix of its own, which is not the token embedding.

> [!notation]
> - $N$ — the normalization. It can have trained gains and biases.
> - $z$ — a vector of the residual stream.
> - $s$ — a positive factor.

## Remarks

- This is the placement called pre-normalization, with a normalization before the output layer. Layer normalization and RMSNorm have the property if the small constant in their denominator is left out. RMSNorm can then normalize every vector that is not zero, and layer normalization every vector whose coordinates are not all equal.
- Everything that is added to the stream has to be trained. A fixed position encoding that is added to the token embedding, or token embeddings that are kept fixed, do not meet the condition. Position encodings inside the attention do.
- What a block computes between its normalization and its output matrix is free: softmax attention, rotary position encodings, gated units or a mixture of experts.
- Normalization after the addition, or at the end of a branch as well, does not meet the condition.
