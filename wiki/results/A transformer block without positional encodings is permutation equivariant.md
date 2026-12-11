---
type: result
summary: A transformer block of the source, with no positional encoding, maps a sequence to a sequence whose tokens are permuted in the same way as the input tokens.
rigor: proved
kind: proposition
provenance: published
source: "[[yun2020transformers]]"
locator: "Claim 1 and Section 2"
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Inductive bias of architectures]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Let a [[Transformers|transformer block]] in the form of [[yun2020transformers]] be a self-attention layer followed by a token-wise feed-forward layer, each with a skip connection, mapping a sequence of token vectors to a sequence of the same length. Then permuting the tokens of the input permutes the token vectors of the output by the same permutation: the block commutes with the action of the symmetric group on the positions. The property holds for every choice of the projection and feed-forward weights, every number of heads and head size, and every feed-forward width; a composition of such blocks, and so a transformer network without positional encodings, is permutation equivariant in the same sense.

```quote
A Transformer block $t^{h,m,r}$ defines a permutation equivariant map from $\mathbb{R}^{d\times n}$ to $\mathbb{R}^{d\times n}$. [...] A Transformer block is permutation equivariant, which we formally prove in Section A. This consequently establishes the permutation equivariance of the class $\mathcal{T}^{h,m,r}$.
```

## Proof

Claim 1 of [[yun2020transformers]], proved in its Appendix A. Write the input as a matrix whose columns are the tokens, and let a permutation matrix act on the right to permute them. The attention score of the source is the transpose of the key projection times the query projection; conjugating it by the permutation matrix and applying the softmax gives the conjugation of the softmax, and the value term and the skip connection carry the permutation through, because the permutation matrix times its transpose is the identity. The token-wise feed-forward layer applies the same map to every column and adds the same bias to every column, so it too commutes with the permutation.

## Remarks

- The source's block omits layer normalization, which simplifies its analysis; the statement is about the block as the source defines it. A token-wise normalization would also commute with a permutation of the tokens, but this note does not claim it for the block with layer normalization.
- The equivariance is a property of the architecture, not of a trained network: it holds for every setting of the weights, and it is why the source restricts its first universality theorem to permutation-equivariant targets ([[A constant-width transformer approximates every continuous permutation-equivariant sequence-to-sequence function]]).
- The source writes the sequence length as `n` and the embedding dimension as `d`; this wiki writes $n$ for the number of samples and $d$ for the input dimension, so the statement above names the tokens and their positions instead of those letters.
