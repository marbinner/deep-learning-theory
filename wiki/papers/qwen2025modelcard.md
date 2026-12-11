---
type: paper
title: "Qwen3-Next-80B-A3B-Instruct"
aliases: ["Qwen3-Next-80B-A3B-Instruct model card"]
authors: [Qwen Team]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/Qwen3-Next-80B-A3B-Instruct
summary: The model card of Qwen3-Next-80B-A3B-Instruct, with the architecture, the size of its training run, its context length, its licence and its configuration.
review: draft
---

## What it shows

- Qwen3-Next-80B-A3B-Instruct is a causal language model with 80B parameters in all and 3B activated for each token, 79B of them outside the embeddings.
- Its 48 layers alternate in a 3:1 hybrid layout: every group of four has three blocks of Gated DeltaNet and MoE followed by one block of Gated Attention and MoE, repeated 12 times.
- The Gated Attention blocks have 16 query heads and 2 key and value heads of dimension 256, with 64 dimensions rotated; the Gated DeltaNet blocks have 32 value heads and 16 query and key heads of dimension 128.
- The mixture-of-experts layers have 512 routed experts of intermediate dimension 512, of which 10 act on a token, and one shared expert.
- It is pretrained on 15T tokens and post-trained; the Instruct model supports only the non-thinking mode and emits no reasoning blocks.
- The context length is 262,144 tokens natively, extensible to 1,010,000 with YaRN.
- The weights are released under the Apache 2.0 licence.

## Limits

- The card states no optimizer, learning-rate schedule, batch size or training precision, and no number for the pretraining data beyond 15T tokens.
- The card names the stabilization techniques only in a list ("zero-centered and weight-decayed layernorm") and does not say where the normalization stands relative to a block or how the blocks are connected.
- The card gives no release date; the Hugging Face record of the repository gives 2025-09-09 as the date it was created.
- The card describes the instruct variant only; the thinking variant of the same size is a separate model with its own card.
