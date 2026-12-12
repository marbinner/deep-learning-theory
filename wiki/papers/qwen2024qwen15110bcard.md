---
type: paper
title: "Qwen1.5-110B model card"
authors: [Qwen Team]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/Qwen/Qwen1.5-110B"
aliases: ["Qwen1.5-110B model card"]
summary: The model card of Qwen1.5-110B, with its architecture, its parameter count, its context length, its licence and its configuration.
review: draft
---

## What it shows

- Qwen1.5-110B is a decoder-only language model of the Qwen1.5 series, which the card calls the beta version of Qwen2, with 111B parameters in the safetensors record and bfloat16 weights.
- The series is built on the Transformer architecture with SwiGLU activation, query, key and value biases in attention, grouped-query attention and a mixture of sliding-window and full attention, but the beta release gives grouped-query attention only to the 32B and 110B models and includes no mixture of sliding-window and full attention.
- The card gives the model a 32,768-token context, a multilingual tokenizer and support for a large number of languages.
- The weights are released under the Tongyi Qianwen License Agreement, and the configuration file of the released weights gives the architectural numbers.

## Limits

- The card lists the model sizes including 110B in its Introduction but gives no exact count in its text; the safetensors record gives 111,209,914,368. It gives no number of pretraining tokens, optimizer, learning-rate schedule, batch size or training precision.
- It says that the model is multilingual but does not describe the composition of the pretraining corpus.
- It describes the base checkpoint and reports no post-training of the 110B chat model.
- It gives no release date; the Hugging Face record of the repository gives 2024-04-25 as the date it was created.
