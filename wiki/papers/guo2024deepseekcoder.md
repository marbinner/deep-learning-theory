---
type: paper
title: "DeepSeek-Coder: When the Large Language Model Meets Programming -- The Rise of Code Intelligence"
authors: ["Daya Guo", "Qihao Zhu", "Dejian Yang", "Zhenda Xie", "Kai Dong", "Wentao Zhang", "Guanting Chen", "Xiao Bi", "Y. Wu", "Y. K. Li", "Fuli Luo", "Yingfei Xiong", "Wenfeng Liang"]
year: 2024
venue: "arXiv preprint"
arxiv: "2401.14196"
summary: Introduces the DeepSeek-Coder series of open code models from 1.3B to 33B parameters, trained from scratch on 2 trillion tokens with repository-level data ordering and fill-in-the-middle, and reports their results on code benchmarks.
review: draft
---

## What it shows

- DeepSeek-Coder is a series of open-source code models from 1.3B to 33B parameters, each trained from scratch on 2 trillion tokens from 87 programming languages, with a base and an instruction-tuned version for each size (Abstract, Section 1).
- The training data is 87% source code, 10% English code-related natural language from GitHub Markdown and StackExchange, and 3% Chinese natural language; the source code is from public repositories created before February 2023 and covers 87 programming languages, 798 GB in 603 million files (Section 2, Section 2.1, Section 2.4).
- Files of a repository are ordered by their dependency so that a file follows the files it invokes, and the corpus is deduplicated at the repository level (Section 2.2, Section 2.3).
- The models are decoder-only Transformers with Rotary Position Embedding; the 33B model uses Grouped-Query Attention with a group size of 8 and FlashAttention v2 (Section 3.3).
- The 33B model has 62 hidden layers, a hidden size of 7168, an intermediate size of 19200, 56 attention heads and SwiGLU activations (Table 2).
- The tokenizer is a byte-pair encoding with a vocabulary of 32,000 tokens (Section 3.2).
- Pretraining combines next-token prediction with fill-in-the-middle at a rate of 0.5 in the prefix-suffix-middle order, and the long-context stage linearly scales RoPE by 4 with a base frequency of 100,000 over an additional 1,000 steps at a sequence length of 16K (Section 3.1, Section 3.6).
- The optimizer is AdamW with decay rates 0.9 and 0.95, a three-stage learning-rate policy with 2,000 warm-up steps, and a final rate of 10% of the initial rate, each stage scaled down by the square root of one tenth (Section 3.4).
- Instruction tuning uses the Alpaca format on 2B tokens with a cosine schedule, 100 warm-up steps and an initial learning rate of 1e-5 (Section 3.7).

## Limits

- The report describes the architecture of the 33B model in Section 3.3 and gives its numbers in Table 2, and it does not state its head dimension, its normalization placement, its residual connection, its training precision or its exact parameter count. The model card ([[deepseek2023codercard]]) and the configuration file of the released weights give the parameter count and the remaining architectural numbers.
- The report's group size of 8 for Grouped-Query Attention does not say whether it counts query heads per key-value head or key-value heads; the configuration file of the released weights gives 56 query heads and 8 key-value heads.
- The report gives the tokenizer a vocabulary of 32,000 (Section 3.2), and the released `tokenizer.json` has 32,000 byte-pair entries and 22 added tokens, 32,022 in all; the configuration's `vocab_size` of 32,256 is the number of rows of the embedding matrix, larger than the tokenizer's vocabulary.
- The report does not give a release date for the weights.
