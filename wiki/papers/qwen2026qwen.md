---
type: paper
title: "Qwen4-35B-A3B model card"
authors: [Qwen Team]
year: 2026
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/Qwen4-35B-A3B
summary: The model card of Qwen4-35B-A3B, with the architecture, the expert layout, the context length, the licence and the thinking modes of the released weights.
aliases: ["Qwen4-35B-A3B model card"]
review: draft
---

## What it shows

- The released model is a causal language model with a vision encoder, trained in a pre-training and a post-training stage, with open weights under the Apache-2.0 licence.
- The language model has 35B parameters with 3B activated per token, plus 20B of n-gram embedding tables and 2B of multi-token-prediction module; its hidden dimension is 2048, it has 40 layers, a token embedding and an output layer of 248,320 entries each, and a native context length of 1,048,576 tokens.
- The 40 layers are laid out in ten blocks of four: three Gated DeltaNet layers, each with 32 value heads and 16 query and key heads of dimension 128, and one Qwen Sparse Attention layer, with 16 query heads, 2 key and value heads of dimension 256, rotary position embeddings of dimension 64, and an indexer of 4 query heads and 1 shared key head of dimension 128 that keeps a budget of 512 blocks, or 2048 tokens.
- Every layer is followed by a mixture-of-experts block with 256 experts of intermediate dimension 512, of which 8 routed experts and 1 shared expert act on each token.
- The residual stream has four branches with a bottleneck rank of 256, read through a gate, a design the card calls the Gated Residual.
- A single n-gram embedding layer of 10,000,000 entries, holding bigrams and trigrams, sits at layer 2.
- The multi-token-prediction module is one layer, trained with multiple steps.
- The model supports thinking control through a reasoning effort with the levels `xhigh`, `high`, `low` and `off`, the last of which disables thinking.

## Limits

- The card gives no number of pre-training tokens, no pretraining data description, no optimizer, learning-rate schedule, batch size or training precision, and no method of post-training beyond the statement that a post-training stage exists.
- It names no routing algorithm for the mixture of experts, and says nothing of where the normalization stands relative to a block, of whether queries and keys are normalized, or of how the input and output embeddings are tied.
- It gives the parameter counts as 35B, 3B, 20B and 2B, without exact counts.
- Its benchmark table is an evaluation of the released checkpoint and says nothing about how the model was trained.
