---
type: paper
title: "QwQ-32B model card"
aliases: ["QwQ-32B model card"]
authors: [Qwen Team]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/QwQ-32B
summary: The model card of QwQ-32B, with its 32.5-billion-parameter architecture, its 64 layers, grouped-query attention, context length, licence and training stages.
review: draft
---

## What it shows

- QwQ-32B is a causal language model of 32.5 billion parameters in all and 31.0 billion outside the embeddings, with 64 layers, 40 query heads and 8 key and value heads in grouped-query attention, and a context of 131,072 tokens.
- Its architecture is that of Qwen2.5: rotary position embeddings, a SwiGLU feed-forward block, RMSNorm, and a query, key and value bias in attention.
- Its training stages are pretraining and post-training, the latter of supervised fine-tuning and reinforcement learning.
- It is a reasoning model that thinks before it answers; the card instructs that every output begin with a thinking block, which the chat template adds when a generation prompt is set.
- The weights are released under the Apache 2.0 licence, and the base model is Qwen/Qwen2.5-32B.
- For prompts longer than 8,192 tokens, YaRN is to be enabled with a factor of 4 and an original maximum of 32,768 positions.

## Limits

- The card gives the parameter count only approximately, as 32.5B and 31.0B, and gives no vocabulary size, head dimension or feed-forward width.
- It gives no pretraining token count or data, no optimizer, learning-rate schedule, batch size or numerical precision, and no reinforcement-learning algorithm or data.
- It states no release date; the record of the repository on Hugging Face gives the date it was created.
- It does not say where normalization stands relative to each block, how the blocks are connected, or whether queries and keys are normalized before their product.
- The benchmark results are shown only in a figure, with no table of numbers.
