---
type: paper
title: "Various Lengths, Constant Speed: Efficient Language Modeling with Lightning Attention"
authors: [Zhen Qin, Weigao Sun, Dong Li, Xuyang Shen, Weixuan Sun, Yiran Zhong]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:41517-41535"
arxiv: "2405.17381"
summary: "Introduces Lightning Attention, a tiled implementation of causal linear attention that computes the intra-block part with the left product and the inter-block part with the right product, so causal linear attention trains at constant speed."
review: draft
---

## What it shows

- Defines Lightning Attention, a tiled implementation of causal linear attention: the query, key and value matrices are divided into blocks of $B$ tokens, each block's output is the sum of an intra-block part, the masked left product of the block, and an inter-block part, the product of the block's queries with the state, a $d \times d$ matrix that accumulates the outer products of the keys and values of all previous blocks (Section 3.2, Algorithm 3).
- Shows that this removes the cumulative sum that causal linear attention needs: the left product within a block is the conventional parallel attention computation, and the right product across blocks goes through the recurrent state, so the computation never needs the cumsum of the causal mask (Section 3.1, Section 3.4).
- Proves that the forward and backward passes cost $O(nd^2 + nBd)$ time, and that with the block size $B \approx d$ this is $O(nd^2)$, linear in the sequence length $n$ (Theorem 3.1).
- Describes the exact I/O-aware implementation: blocks are loaded from HBM to on-chip SRAM, the intra- and inter-block operations are computed there, the state is updated and accumulated in SRAM, and the sum is written back to HBM (Section 3.4, Algorithm 4).
- Builds TransNormerLLM on it: a transformer whose token mixing is gated linear attention with linearized relative position encoding with exponential decay, and whose channel mixing is a simple gated linear unit (Section 4).
- Reports that TransNormerLLM maintains a consistent training speed regardless of the sequence length under fixed memory consumption, and reaches lower training losses than LLaMA with FlashAttention-2 and than the non-transformer models HGRN and TNN in their setting (Section 1, Figure 1; Section 5.2).
- Shows in the appendices that the tiling extends to linear attention with exponential decay, the variant used by TransNormerLLM's positional encoding (Appendix A, Appendix B).

## Limits

The claim of constant training speed is measured on the authors' models and hardware, not proved for every setting; the complexity bound is for the arithmetic of one layer, with the block size $B$ fixed. The paper does not compare against sparse-attention or state-space alternatives at scale, and its losses are against models the authors trained themselves in the same setting. The paper does not discuss the floating-point implementation of the state, and it notes that the linear-attention kernels themselves had been studied before (Katharopoulos et al., 2020; Hua et al., 2022); the contribution is the tiled, I/O-aware computation of the causal version.