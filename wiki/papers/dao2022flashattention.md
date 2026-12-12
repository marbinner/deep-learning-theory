---
type: paper
title: "FlashAttention: Fast and Memory-Efficient Exact Attention with IO-Awareness"
authors: [Tri Dao, Daniel Y. Fu, Stefano Ermon, Atri Rudra, Christopher Ré]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2205.14135"
summary: Introduces FlashAttention, an IO-aware algorithm that computes exact attention with tiling and recomputation, so that the large attention matrix is never written to GPU high bandwidth memory.
review: draft
---

## What it shows

- Defines FlashAttention, an algorithm that computes exact attention — the same output as the standard implementation, the softmax of the query-key scores times the values, the scores written unscaled — with $\mathrm{O}(N^2 d_{\text{head}})$ FLOPs and $\mathrm{O}(N)$ additional memory beyond the inputs and the output, where $N$ is the sequence length and $d_{\text{head}}$ the head dimension (Theorem 1, Section 3.1).
- The algorithm splits the queries, keys and values into blocks, computes the softmax incrementally block by block with running statistics (the row-wise maximum and the row sums of the exponentiated, max-shifted scores), and recomputes the attention matrix on-chip in the backward pass from the stored output and statistics instead of storing it (Section 3.1).
- Proves that with on-chip SRAM of size $M$ and $d_{\text{head}} \le M \le Nd_{\text{head}}$, standard attention requires $\asymp Nd_{\text{head}} + N^2$ HBM accesses while FlashAttention requires $\asymp N^2 d_{\text{head}}^2 M^{-1}$ (Theorem 2, Section 3.2; the source writes both with `\Theta`, the letter the wiki keeps for the neural tangent kernel), and that no exact attention algorithm does asymptotically better for all $M$ in that range (Proposition 3).
- Extends the algorithm to block-sparse attention with a block-sparsity mask, whose HBM accesses are smaller by the fraction of nonzero blocks (Proposition 4, Section 3.3).
- Reports that FlashAttention trains BERT-large 15% faster than the MLPerf 1.1 speed record (17.4 vs 20.0 minutes to 72.0% accuracy), GPT-2 up to 3× faster than the HuggingFace implementation and 1.7× faster than Megatron-LM at the same perplexity, and Long-Range Arena 2.4× faster than standard attention at equal accuracy (Section 4.1, Tables 1–3).
- Reports that the memory footprint grows linearly in the sequence length and is up to 20× smaller than exact attention baselines (Section 4.3), and that FlashAttention enables the first Transformers with better-than-chance performance on Path-X (61.4% at sequence length 16K) and, with block sparsity, on Path-256 (63.1% at 64K) (Section 4.2, Table 6).

> [!notation]
> - $N$ — the number of tokens of the sequence: the number of rows of the query, key and value matrices. The source writes `N`.
> - $d_{\text{head}}$ — the head dimension, the number of columns of the key and value matrices. The source writes `d`.
> - $M$ — the size of the on-chip SRAM of the GPU. The source writes `M`.
> - $\mathrm{O}$ — the output of the attention: one row per query token. The source writes it in bold, `O`.

## Limits

- The IO analysis counts accesses between GPU high bandwidth memory and on-chip SRAM; the runtime gains are measured on NVIDIA GPUs (A100, RTX 3090, T4), and the speedup varies between hardware generations with their HBM bandwidth and SRAM size (Section 2.1, Appendix E.5).
- Recomputation increases the FLOP count of the backward pass; the speed comes from the reduced memory traffic, and the paper measures it rather than deriving it (Section 3.1, Figure 2).
- The block-sparse extension is approximate: it computes only the nonzero blocks of a fixed block-sparsity mask, so its output differs from exact attention (Section 3.3).
