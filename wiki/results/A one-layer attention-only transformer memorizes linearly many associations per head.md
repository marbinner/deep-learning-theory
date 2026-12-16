---
type: result
summary: A one-layer attention-only language transformer with embedding dimension 2, h heads and head dimension E at most 2 memorizes at least h times E plus two sequence-to-next-token associations under the unique next-token condition.
rigor: proved
kind: corollary
provenance: published
source: "[[dana2024memorization]]"
locator: "Corollary 1"
about: ["[[Memorization capacity of transformers]]"]
assumes: ["[[Attention-only transformer]]", "[[Unique next token for every sequence]]"]
independent-of: [data, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
review: draft
---

For a dictionary of $V$ tokens and sequences of length $T$, under the [[Unique next token for every sequence|unique next-token condition]], there is a one-layer [[Attention-only transformer]] with embedding dimension $2$, $h$ attention heads and inner head dimension $E\le2$ that memorizes at least $hE+2$ associations between a token sequence and its next token, using $2T+4V+8hE$ parameters.

```quote
Under Assumption 1, there exist an AoT $\mathcal{T}$ with embedding dimension 2, $H$ attention heads and $d_{h}$ inner head dimension, which can memorize at least $T_{0}=Hd_{h}+2$ associations, using $2(S+2N+4(T_{0}-2))$ parameters.
```

> [!notation]
> - $T$ — the length of the input sequence; the source writes it `S`.
> - $V$ — the size of the token dictionary; the source writes it `N`.
> - $h$ — the number of heads of a multi-head attention layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $E$ — the head dimension of a multi-head attention layer; the source writes it `d_h`.
> - $U$ — the subscript naming the unembedding matrix $W_U$ of the attention-only transformer.

## Proof

The source proves Corollary 1 from Theorem 1 in Section 4.1. Writing a one-layer attention-only transformer as a linear unembedding applied to the token's embedding plus the sum of the attention head outputs, the proof first shows that the attention patterns across $T_0$ sequences can be chosen so that the matrix of concatenated head outputs and token embeddings has rank at least $\min(T_0, hE+2)$. It then fixes the unembedding $W_U=W$ to that of the optimal sequence encoder and solves a linear system for the attention output matrix $W_O$ so that the sequence embedding equals the encoder's and every sequence—next-token pair receives its label as the maximum logit. The skip connection is represented by an additional head of dimension $d$ in the limit of large inverse temperature, which accounts for the approximation term in the general Theorem 1; taking the embedding dimension to be 2 and the head dimension to be $E$ with $E\le2$ gives the stated association count and parameter count.

## Remarks

- The source writes `H` for the number of heads, `S` for the sequence length, `N` for the dictionary size and `d_h` for the head dimension; this wiki writes $h$, $T$, $V$ and $E$ for them. The paper's model requires $d_h\le d$ (Section 2); with embedding dimension 2 this restricts the head dimension to $E\le2$.
- The corollary is a worst-case existence statement: it says there are parameters that memorize at least $hE+2$ associations, not that training finds them, and it does not require the context length to be smaller than the embedding dimension, unlike [[A single multi-head attention layer memorizes linearly many examples per head]].
- The source's Theorem 1 also bounds the KL divergence of the best attention-only transformer on the distribution task by that of the best sequence encoder plus an approximation term, and shows a rank-$d$ bottleneck when the embedding dimension is smaller than the number of tokens minus one (Propositions 1 and 2).
