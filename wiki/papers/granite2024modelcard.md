---
type: paper
title: "Granite-3.0-8B-Base model card"
authors: ["Granite Team, IBM"]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/ibm-granite/granite-3.0-8b-base
summary: The model card of Granite-3.0-8B-Base, with its architecture table, its two-stage pretraining on 12 trillion tokens, its Apache 2.0 licence and its release date.
review: draft
---

## What it shows

- Granite-3.0-8B-Base is a decoder-only dense Transformer language model of 8.1 billion parameters, trained from scratch on 10 trillion tokens and then 2 trillion tokens.
- Its architecture table gives an embedding size of 4096, 40 layers, an attention head size of 128, 32 attention heads, 8 key and value heads, an MLP hidden size of 12,800 with the SwiGLU activation, a sequence length of 4096 and RoPE positions.
- The model uses grouped-query attention, RMSNorm and shared input and output embeddings.
- The weights are released on Hugging Face under the Apache 2.0 licence on October 21st, 2024, and the repository reports 8,170,835,968 parameters in its safetensors metadata.

## Limits

- The card's text gives the parameter count only as 8.1 billion; the exact count is in the repository's safetensors metadata, not in the card's prose.
- It does not give the vocabulary size, the optimizer, the learning-rate schedule, the batch size or the precision of training.
