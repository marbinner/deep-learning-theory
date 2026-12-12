---
type: paper
title: "MoBA: Mixture of Block Attention for Long-Context LLMs"
authors: ["Enzhe Lu", "Zhejun Jiang", "Jingyuan Liu", "Yulun Du", "Tao Jiang", "Chao Hong", "Shaowei Liu", "Weiran He", "Enming Yuan", "Yuzhi Wang", "Zhiqi Huang", "Huan Yuan", "Suting Xu", "Xinran Xu", "Guokun Lai", "Yanru Chen", "Huabin Zheng", "Junjie Yan", "Jianlin Su", "Yuxin Wu", "Neo Y. Zhang", "Zhilin Yang", "Xinyu Zhou", "Mingxing Zhang", "Jiezhong Qiu"]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025), pp. 17790-17815"
arxiv: "2502.13189"
summary: "Introduces MoBA, a block-sparse attention in which a top-k gate over mean-pooled keys selects the key-value blocks each query attends to, deployed to support Kimi's long-context requests."
review: draft
---

## What it shows

- Introduces MoBA, an attention layer that applies the principles of mixture of experts to the attention mechanism itself, rather than to the feed-forward layers (Abstract, Section 1).
- Each query attends to a subset of keys and values selected by a gate: the context of length `N` is divided into blocks of size `B`, the affinity of a query for a block is the inner product of the query with the mean-pooled keys of the block, and a top-$k$ gate keeps the $k$ highest-scoring blocks (Section 2.2, Equations 2–6).
- Causality is kept in two ways: no query is routed to a future block, and every token is routed to its own current block, with a causal mask inside it, since mean pooling over the whole current block would leak information from future tokens (Section 2.2).
- Sliding-window attention and attention sink are two special cases of MoBA, with a gating network that always picks the most recent blocks and one that always picks the first and the recent blocks, so MoBA can approximate many static sparse attention architectures (Section 2.2).
- Implements MoBA with FlashAttention and DeepSpeed-MoE techniques: query tokens are grouped by their assigned blocks, block-wise attention is computed with variable-length FlashAttention, and the outputs of the current block and of the historical blocks are combined by online softmax (Section 2.3, Algorithm 1).
- Reports scaling-law experiments at 568M to 2.1B parameters on 10.8B to 36.9B tokens, at a sequence length of 8K with block size 512 and top-3, where the validation loss of MoBA stays within about $10^{-3}$ of full attention, and at 32K where the trailing loss gap of MoBA narrows as the models grow (Section 3.1, Figure 3).
- Reports an ablation on fine-grained block segmentation: at fixed sparsity in a 1.5B model with a 32K context, the coarsest setting (2 blocks of 8) loses about $10^{-2}$ in validation loss against the finer settings (Section 3.1, Figure 4).
- Reports a two-stage hybrid recipe — MoBA on 90% of the tokens of a 1.5B model, then full attention on the remaining 10% — that reaches a position-wise loss nearly identical to full attention, and a layer-wise hybrid that keeps the last several layers as full attention and reduces the supervised fine-tuning loss (Section 3.2); the 1M-token model keeps its last three layers as full attention (Section 3.3).
- Reports that a Llama-3.1-8B base model continually pretrained to 1M tokens with MoBA, at block size 4096 and top-12, scores nearly like the full-attention baseline on long-context benchmarks, with 0.7818 against 0.7849 on RULER at 128K (Section 3.3, Table 2).
- Reports that the attention layer of the MoBA model is faster than FlashAttention at every context length tested, up to 6.5x when prefilling 1M tokens, and that at 10M tokens, with fixed top-k and number of blocks, it achieves a 16x reduction in attention computation time (Section 3.4, Figure 2).
- States that MoBA has been deployed to support Kimi's long-context requests (Abstract).

## Limits

- The paper is an architecture report with experiments: no theorem bounds the approximation error of the selected attention or its output against full attention.
- The sparsity numbers are settings of the experiments — block sizes 512 and 4096 with top-3 and top-12 — and the definition leaves both free.
- The hybrid and layer-wise results are about training recipes for one 1.5B model and one continually pretrained 8B model; the paper does not say whether it releases those checkpoints.
- The efficiency numbers are forward-pass timings against FlashAttention on the paper's hardware, not end-to-end training throughput.
- The author list follows the arXiv record this note cites: the published NeurIPS 2025 version lists the twenty-first author as "Yutao Zhang" where the arXiv record lists "Neo Y. Zhang", and the two records of the paper disagree on this name.
