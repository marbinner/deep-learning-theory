---
type: assumption
summary: The objective penalizes a transformer by its depth, heads, precision, rank of value matrices, norms of its parameters and of its positional attention products, and does not penalize its width.
axis: objective
source: "[[huang2025formal]]"
locator: "Definition 5"
review: draft
---

The objective is a regularizer of the transformer, the sum of:

1. its depth and its number of heads;
2. the numbers of bits of precision of its parameters and of its attention logits;
3. the largest rank of a value matrix;
4. the largest norms of the products of key and query matrices, of the value matrices and of the matrices of the feed-forward blocks, and the norm of the unembedding matrix;
5. the largest norms of the positional encodings, of the token embeddings and of the biases;
6. the sum over layers, heads and positions of the squares of the attention products between the first positional encoding and the positional encoding at each position.

The width of the transformer does not enter it.

```quote
Define $\mathcal{R}(T)$ as the sum of (1) $L+H$; (2) the precision $p$ used in Definition 4; the precision $p$ used for rounding attention logits and the output of $\exp(\cdot)$ (Section 2); (3) $\max_{l,h}rank({\bm{V}}_{l,h})$;
```

## Remarks

- The last term discourages attention between far-apart positions, which never occur together in training. The source notes that standard training does not use it, but that standard initialization tends to keep it bounded when the width is large, so that it captures an implicit bias of initialization and training (its Appendix G.1).
- The source writes the regularizer as `R(T)`, the depth as `L` and the number of heads as `H`.
