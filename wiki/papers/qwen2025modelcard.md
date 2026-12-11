---
type: paper
title: "Qwen3-235B-A22B model card"
authors: [Qwen Team]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/Qwen/Qwen3-235B-A22B
summary: The model card of Qwen3-235B-A22B, with the model's size, layers, attention heads, experts, context length and licence.
review: draft
---

## What it shows

- Qwen3-235B-A22B is a causal language model with 235B parameters in all and 22B activated, 234B of them outside the embeddings, 94 layers, 64 query heads and 4 key and value heads in grouped-query attention, 128 experts of which 8 act on a token, and a context length of 32,768 tokens natively and 131,072 with YaRN.
- The default `max_position_embeddings` of the configuration is 40,960, which the card explains as 32,768 tokens reserved for outputs and 8,192 for typical prompts.
- The weights are released under the Apache 2.0 licence, and the card cites the technical report as the description of the model.
- The repository of the released weights was created on 2025-04-27.

## Limits

- The card gives no number of pre-training tokens, no optimizer, no schedule, no precision and no description of the normalization, the activation or the residual connections; those are read from the technical report or the published configuration file.
- The card gives the context length as 32,768 natively and 131,072 with YaRN, while the released configuration sets `max_position_embeddings` to 40,960; the card explains the 40,960 as 32,768 tokens reserved for outputs and 8,192 for typical prompts.
