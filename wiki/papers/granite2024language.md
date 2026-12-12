---
type: paper
title: "Granite 3.0 Language Models"
authors: ["Granite Team, IBM"]
year: 2024
venue: "IBM technical report"
url: https://github.com/ibm-granite/granite-3.0-language-models/blob/main/paper.pdf
summary: The technical report of the Granite 3.0 family, with the architecture of its dense and mixture-of-experts models, their two-stage pretraining, the post-training of the instruct checkpoints and the evaluation results.
review: draft
---

## What it shows

- Granite 3.0 is a family of open foundation models of 2B and 8B dense parameters and 1B-A400M and 3B-A800M mixture-of-experts parameters, released under the Apache 2.0 licence.
- The dense 2B and 8B models are decoder-only Transformers with grouped-query attention, RoPE, SwiGLU feed-forward blocks, RMSNorm before every attention and MLP layer, and shared input and output embeddings; the 8B model has 40 layers, an embedding size of 4096, 32 attention heads of size 128, 8 key and value heads, an MLP hidden size of 12,800 and a sequence length of 4096.
- The dense models are trained from scratch in two stages, 10 trillion tokens and then 2 trillion tokens, with AdamW, a power learning-rate scheduler with a linear warmup, and a batch size of 4 million tokens.
- The instruct checkpoints are post-trained from the base checkpoints by supervised fine-tuning and by alignment with PPO, BRAIn and best-of-N sampling.

## Limits

- The report does not give an exact parameter count, but rounds it to 8.1 billion for the 8B dense model.
- It does not state the number format of training, nor where the normalization stands relative to the residual branch beyond saying that it normalizes the input of each attention and MLP layer.
- It describes the learning-rate schedule as the power scheduler of Shen et al. (2024c).
