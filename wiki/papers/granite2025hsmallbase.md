---
type: paper
title: "Granite-4.0-H-Small-Base model card"
authors: ["Granite Team, IBM"]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/ibm-granite/granite-4.0-h-small-base
summary: The model card of Granite-4.0-H-Small-Base, with the architecture of the released weights, their four-stage pretraining on about 23 trillion tokens, the licence and the release date.
aliases: ["Granite 4.0 H-Small base model card"]
review: draft
---

## What it shows

- Granite-4.0-H-Small-Base is a decoder-only mixture-of-experts Transformer of 32 billion parameters, 9 billion of them active on one token, built from grouped-query attention, Mamba2, mixture-of-experts layers with shared experts, SwiGLU, RMSNorm and shared input and output embeddings.
- The model has 40 layers, 4 of them attention layers and 36 Mamba2 layers, an embedding size of 4096, 32 attention heads of size 128, 8 key and value heads, 72 experts of hidden size 768 with 10 active, shared experts of hidden size 1536, a sequence length of 128K, no positional embedding and 128 Mamba2 heads of state size 128.
- It is trained from scratch on approximately 23 trillion tokens in four stages: 15, 5, 2 and 0.5 trillion tokens, with a power scheduler for the learning rate in the first two stages, an exponential decay in the third and a linear decay to zero in the fourth.
- The training data are a mix of open source and proprietary data, and the weights are released under the Apache 2.0 licence on October 2nd, 2025.

## Limits

- The card gives the number of parameters only as 32 billion and the active number as 9 billion; it does not give the exact parameter count, the optimizer, the batch size or the precision of training.
- It gives the head dimension only as the "attention head size" of 128 in the table, and it does not say where the normalization stands in a block.
- It reports no training data mixture beyond "a mix of open source and proprietary data" and no token count for any stage other than the four stage totals.
