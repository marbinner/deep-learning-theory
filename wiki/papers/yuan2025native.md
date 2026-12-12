---
type: paper
title: "Native Sparse Attention: Hardware-Aligned and Natively Trainable Sparse Attention"
authors: [Jingyang Yuan, Huazuo Gao, Damai Dai, Junyu Luo, Liang Zhao, Zhengyan Zhang, Zhenda Xie, Yuxing Wei, Lean Wang, Zhiping Xiao, Yuqing Wang, Chong Ruan, Ming Zhang, Wenfeng Liang, Wangding Zeng]
year: 2025
venue: "Proceedings of the 63rd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), ACL 2025, pp. 23078-23097"
doi: "10.18653/v1/2025.acl-long.1126"
arxiv: "2502.11089"
summary: "Introduces NSA, a hardware-aligned sparse attention trained end to end, whose keys and values are replaced per query by compression, selection and sliding-window branches, and reports its pretraining and efficiency."
review: draft
---

## What it shows

- Presents NSA, a Natively trainable Sparse Attention mechanism, whose keys and values are replaced for each query by a compact set built through three branches — coarse-grained token compression, fine-grained token selection and a sliding window — combined by a learned gate, so that the mechanism is trained end to end with the rest of the model (Abstract, Sections 3.2 and 3.3).
- Defines the three branches: token compression maps each block of keys, and of values, to a single compressed key, and of value, through a learnable MLP with intra-block position encoding (Section 3.3.1, Eq. 7); token selection scores blocks by the attention of the compression branch, keeps the tokens of the top-scoring blocks, and shares the scores across the heads of a group when the key-value cache is shared (Section 3.3.2, Eqs. 8–12); the sliding window keeps the most recent tokens and each branch has its own keys and values, to prevent shortcut learning (Section 3.3.3).
- Implements the mechanism with hardware-aligned kernels: Triton kernels with group-centric query loading and shared key-value fetching, so that the heads of a group load one sparse block index set together (Section 3.4).
- Pretrains a 27B-parameter, 3B-active-parameter GQA and mixture-of-experts backbone with NSA on 270B tokens, first on 8k-length texts then on 32k-length texts with YaRN, and reports that its pretraining loss declines smoothly and lies below that of a full-attention baseline trained on the same data (Section 4.1, Figure 4).
- Reports that the model pretrained with NSA keeps up with or exceeds the full-attention baseline on general benchmarks — on 7 of 9 benchmarks in their table — and reaches the highest average score on [[LongBench]] among the baselines they compare, +0.032 over full attention (Sections 4.3, Tables 1 and 2).
- Reports perfect retrieval accuracy across all positions of a 64k-context needle-in-a-haystack test (Section 4.3, Figure 5).
- Reports that after supervised fine-tuning on 10B tokens of 32k-length reasoning traces distilled from DeepSeek-R1, the NSA variant scores above the full-attention variant on AIME 2024 at both an 8k and a 16k generation limit (Section 4.3, Table 3).
- Reports kernel speedups on an 8-GPU A100 system against Triton FlashAttention-2: up to 9.0x forward and 6.0x backward at a 64k context length, and decoding loads at most the compressed tokens, the selected tokens and the window tokens, giving up to an 11.6x speedup at 64k (Section 5, Figure 6, Table 4).
- Reports that two alternative blockwise token-selection strategies — an auxiliary-loss-based importance estimation and the heuristic Quest-style selection — exhibited inferior training loss against NSA and Full Attention on a 3B-parameter model (Section 6.1, Figure 7), and that clustering-based strategies, while theoretically feasible for training and inference, face computational, optimization and implementation bottlenecks that limit their effectiveness for real-world deployment (Section 6.1).

## Limits

The paper is an experimental study of one mechanism: no theorem bounds what the sparse attention can represent or how far its output is from full attention. The experiments use one 27B-parameter backbone and one 3B-parameter model for the comparison of selection strategies; the paper reports no result on other model sizes. The paper does not release a trained model or code, and gives no statement about the latency of the published DeepSeek models. The efficiency numbers are measured on an 8-GPU A100 system with Triton kernels, not on every hardware generation.