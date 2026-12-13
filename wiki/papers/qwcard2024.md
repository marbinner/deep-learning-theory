---
type: paper
title: "Qwen1.5-72B model card"
aliases: ["Qwen1.5-72B model card"]
authors: [Qwen Team]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/Qwen/Qwen1.5-72B"
summary: The model card of Qwen1.5-72B, with its architecture, its parameter count, its context length, its licence and its configuration.
review: draft
---

## What it shows

- Qwen1.5-72B is a decoder-only language model of the Qwen1.5 series, which the card calls the beta version of Qwen2, with 72B parameters in its name and bfloat16 weights in the repository.
- The series is built on the Transformer architecture with SwiGLU activation, query, key and value biases in attention, grouped-query attention and a mixture of sliding-window and full attention, but the beta release gives grouped-query attention only to the 32B model and includes no mixture of sliding-window and full attention.
- The card gives the model a 32K context, a multilingual tokenizer and support for a large number of languages, and names the Qwen Technical Report as its citation.
- The weights are released under the Tongyi Qianwen License Agreement, and the configuration file of the released weights gives the architectural numbers.

## Limits

- The card lists the model sizes including 72B in its Introduction but gives no exact count in its text; the safetensors record gives 72,287,920,128. It gives no number of pretraining tokens, optimizer, learning-rate schedule, batch size or training precision.
- It says that the model is multilingual but does not describe the composition of the pretraining corpus.
- It describes the base checkpoint and reports no post-training of the 72B chat model.
- It gives no release date; the Hugging Face record of the repository gives 2024-01-23 as the date it was created.
- It names grouped-query attention among the architecture of the series while the configuration of this checkpoint gives 64 key and value heads for 64 query heads, which is multi-head attention.