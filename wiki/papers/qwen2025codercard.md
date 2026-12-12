---
type: paper
title: "Qwen3-Coder-480B-A35B-Instruct"
aliases: ["Qwen3-Coder model card"]
authors: [Qwen Team]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/Qwen3-Coder-480B-A35B-Instruct
summary: The model card of Qwen3-Coder-480B-A35B-Instruct, with the size of the model, its layer, head and expert counts, its context length and its licence.
review: draft
---

## What it shows

- Qwen3-Coder-480B-A35B-Instruct is a causal language model with 480B parameters in all and 35B activated for each token.
- It has 62 layers, 96 query heads and 8 key and value heads, 160 experts of which 8 act on a token, and a context length of 262,144 tokens natively.
- It supports only the non-thinking mode and does not generate reasoning blocks.
- The weights are released under the Apache 2.0 licence; the configuration file of the released weights is in the model repository.

## Limits

- The card states no optimizer, learning-rate schedule, batch size or training precision, and no number for the pretraining data.
- It gives the parameters as 480B in all and 35B active, rounded, and does not give the width, the feed-forward width, the head dimension, the vocabulary or the tying of the embeddings; those are read from the configuration file.
- It gives no release date; the announcement that introduces the model is dated 2025-07-22.
