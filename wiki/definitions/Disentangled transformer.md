---
type: definition
kind: object
axis: architecture
summary: An attention-only transformer in which every head appends its output to the vector at a position as new coordinates, instead of adding it, so that the outputs of the heads stay apart.
source: "[[nichani2024transformers]]"
locator: "Definition 3; equivalence in Theorem 3, Appendix A"
architectures: ["[[Transformers]]"]
uses: ["[[Attention-only transformer]]"]
review: draft
---

A **disentangled transformer** is an attention-only transformer with one-hot token and position vectors, changed in two ways. Each head has a single trained matrix in place of the product of its query and key matrices, and no value matrix: it copies what it attends to. The copy is appended to the vector at the position as new coordinates and not added to it. After the last layer a linear map reads out the prediction. With $J$ heads in a layer, the length of the vector at a position grows by a factor $J+1$ in that layer.

```quote
Friedman et al. [15] thus consider a transformer model in which the residual stream is disentangled, and the outputs of each attention layer are appended to the residual stream. The dimension of the residual stream thus grows with the depth.
```

> [!notation]
> - $J$ — the number of heads in a layer.

## Remarks

- The source proves that such a network can compute every function that an ordinary [[Attention-only transformer|attention-only transformer]] of the same depth and number of heads computes, and the reverse if the ordinary one is wide enough (Theorem 3). That is a statement on the functions. Training the two need not follow the same path.
- The case of two layers with one head each, with position vectors in place of one-hot vectors, is the [[Disentangled two-layer transformer with merged key-query matrices]].
