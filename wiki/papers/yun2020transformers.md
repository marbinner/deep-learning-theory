---
type: paper
title: "Are Transformers universal approximators of sequence-to-sequence functions?"
authors: [Chulhee Yun, Srinadh Bhojanapalli, Ankit Singh Rawat, Sashank J. Reddi, Sanjiv Kumar]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1912.10077"
summary: Proves that transformers of constant width are universal approximators of continuous sequence-to-sequence functions, with or without trainable positional encodings; the worst-case depth grows exponentially with the input dimension.
review: draft
---

## What it shows

- A transformer network with two heads, head size 1 and feed-forward width 4 — constant in the sequence length $n$ and the embedding dimension $d$ — approximates every continuous permutation-equivariant function with compact support, in the $L_p$ distance over inputs, for every $1 \leq p < \infty$ (Theorem 2).
- With trainable positional encodings the permutation-equivariance restriction is removed: such a network approximates every continuous function from a compact domain of $\mathbb{R}^{d\times n}$ to $\mathbb{R}^{d\times n}$ (Theorem 3).
- The key step is that self-attention layers can compute *contextual mappings* — values that are distinct for every token of every input and different across inputs (Lemma 6) — despite using only pairwise interactions and weights shared across tokens; the token-wise feed-forward layers then map these values to the output.
- The construction needs $O(n(1/\delta)^{dn}/n!)$ blocks to reach accuracy $\delta$, and the paper argues this exponential dependence on $dn$ cannot be avoided in the worst case, so the construction is optimal in the order of parameters (Section 4.4).

> [!notation]
> - $\delta$ — the side length of the cubes of a grid on the input domain, which sets the accuracy of the approximation.

## Limits

- Universality is a statement about what the architecture can represent with the best weights, at any length and width: it says nothing about whether training finds those weights, and the number of blocks the construction needs grows exponentially with the input dimension $d$ (Section 4.4).
- The targets are continuous maps on compact domains (or with compact support); no rate in terms of smoothness of the target is proved.
- The paper's experiments with simpler alternatives to dot-product attention are preliminary and do not bear on the theorems.
