---
type: paper
title: "Generating Long Sequences with Sparse Transformers"
authors: [Rewon Child, Scott Gray, Alec Radford, Ilya Sutskever]
year: 2019
venue: "arXiv preprint"
arxiv: "1904.10509"
summary: "Introduces the Sparse Transformer, whose factorized sparse attention patterns cut the cost of self-attention from quadratic to the sequence length times its square root, and trains it on images, text and audio."
review: draft
---

## What it shows

- Introduces factorized self-attention: the full attention over a sequence of length `n` is split across `p` heads, each of which attends to a subset `A_i^(m)` of the positions `j <= i`, the subsets being of size at most of order `n^(1/p)` and chosen so that every pair `j <= i` is joined by a path of at most `p+1` positions; the cost falls from `O(n^2)` to `O(n n^(1/p))` (Abstract and Sections 4.2 and 4.3).
- Gives two patterns for `p = 2`: strided attention, with one head on the previous `l` positions and the other on every `l`th position, where `l` is close to `sqrt(n)`; and fixed attention, with one head on the block of `l` positions that contains the output and the other on the `c+1` positions that end at each block's boundary, with `c` in `{8, 16, 32}` for `l` in `{128, 256}` (Section 4.3).
- Defines the Sparse Transformer: the factorized heads are used one attention type per residual block, merged into one head, or combined with multi-head attention; the residual block is the pre-activation block with layer normalization and GELU, and the output projections are initialized with a factor $1/\sqrt{2L}$ for $L$ layers (the source writes `N`); position embeddings are learned; attention weights are recomputed in the backward pass; the kernels compute blocks of the sparse matrix; and training is mixed-precision (Sections 5.1 to 5.6).
- Reports density-modeling results: 2.80 bits per dim on CIFAR-10 with a 59M-parameter strided model of 128 layers, 0.99 bits per byte on Enwik8 with a 95M-parameter fixed model of 30 layers at a context of 12,288 tokens, 3.44 bits per dim on ImageNet 64×64 with a 152M-parameter strided model of 48 layers, and 1.97 bits per byte on classical music with a 152M-parameter strided model at 65,536 timesteps (Table 1 and Sections 7.1 to 7.4).
- Reports that the sparse patterns ran faster per iteration than dense attention and that on Enwik8 the fixed pattern reached a lower bits per byte than dense attention, while strided attention did worse there (Table 2 and Section 7.2).
- Reports that Enwik8 performance rose monotonically with the evaluation context length, up to 12,160 of the 12,288 training tokens (Table 3), and trains a 3M-parameter model on sequences of 1,048,576 timesteps (Table 4).

## Limits

The paper gives no proof that the factorized patterns preserve the quality of full attention: its case for them is the density-modeling results of Section 7, and it says that a predetermined pattern cannot learn the same mappings as the global and data-dependent attention patterns that it visualizes in a 128-layer CIFAR-10 model (Section 4.1). The comparison of sparse with dense attention is of bits per byte and time per iteration on two datasets (Table 2), and the models of Table 1 differ in size and depth; the state-of-the-art figures are compared with numbers reported by other papers. The formal definition of the fixed pattern is written with a bracket typo (`A_i^(2) = {j : j mod l in {t, t+1, ..., l}`, with `t = l - c`), so the set it means is read from the example that follows, in which positions 120-128 are attended for a stride of 128 and `c = 8`. The paper reports no decoding state and no key-value cache, and its longest trained sequence is 1,048,576 timesteps, with a 3M-parameter model.
