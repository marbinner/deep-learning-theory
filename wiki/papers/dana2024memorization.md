---
type: paper
title: "Memorization in Attention-only Transformers"
authors: [Léo Dana, Muni Sreenivas Pydi, Yann Chevaleyre]
year: 2025
venue: "AISTATS 2025"
arxiv: "2411.10115"
summary: Proves that a one-layer attention-only language transformer memorizes H times head dimension plus embedding dimension associations without a context-size limit, and bounds distribution memorization through a sequence-encoder bottleneck.
review: draft
---

## What it shows

- Defines a one-layer attention-only language transformer: token and positional embeddings, multi-head self-attention with a residual connection and unembedding to next-token logits (Section 2, Eqs. (1)–(2)). It fits the [[Attention-only transformer]] definition of the wiki.
- Defines the association task, where each token sequence has a unique next token, and the distribution task, where the model approximates a conditional distribution in KL divergence (Sections 2–3).
- Proves that a one-layer attention-only transformer with embedding dimension 2, $h$ heads of head dimension $E$ memorizes at least $hE+2$ sequence-to-next-token associations under the [[Unique next token for every sequence|unique next-token condition]], using $O(\text{sequence length}+\text{dictionary size}+hE)$ parameters (Corollary 1). See [[A one-layer attention-only transformer memorizes linearly many associations per head]].
- Bounds the KL divergence of the best attention-only transformer from above by that of the best sequence encoder plus an approximation term (Theorem 1), and shows a rank-$d$ bottleneck for distribution memorization (Propositions 1–2).
- Reports experiments on trained attention-only transformers on bigram tasks: accuracy grows linearly in the number of heads and quadratically in head dimension at fixed embedding dimension, with the quadratic head-dimension scaling becoming linear at a larger embedding dimension (Section 5.1 and Appendix B.1).

> [!notation]
> - $h$ — the number of attention heads; the source writes it `H`, which this wiki gives to the Hessian.
> - $E$ — the head dimension; the source writes it `d_h`.

## Limits

- Corollary 1 is a worst-case existence statement; it does not say training reaches the construction, and the experiments measure average accuracy under a uniform prior (Section 5.1).
- The bound is for one layer and for associations with a unique next token; the distribution task allows approximate memorization and depends on the entropy of the target distribution (Theorem 1 and Theorem 2).
- The model has no MLP layers, and the paper's experiments find that an MLP-based transformer with the same parameter count memorizes worse under its training budget; the authors attribute this to optimization (Section 5.2).
- The paper is published at AISTATS 2025 (PMLR 258:3133-3141).
