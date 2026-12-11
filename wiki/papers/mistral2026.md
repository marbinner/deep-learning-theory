---
type: paper
title: "Introducing Mistral Small 4"
authors: [Mistral AI]
year: 2026
venue: "Mistral AI blog"
url: "https://mistral.ai/news/mistral-small-4/"
summary: Mistral AI's announcement of Mistral Small 4 of 16 March 2026, with the model's mixture-of-experts sizes, its multimodal input, its configurable reasoning and its licence.
review: draft
---

## What it shows

- Mistral Small 4 was announced on 16 March 2026 and released under the Apache 2.0 licence, as the next major release in the Mistral Small family (opening paragraphs).
- It is the first Mistral model to unify the capabilities of Magistral for reasoning, Pixtral for multimodal input and Devstral for agentic coding in a single model, with a configurable reasoning effort (opening paragraphs).
- The architecture is a mixture of experts with 128 experts, 4 of them active per token, 119 billion parameters in all and 6 billion active parameters per token, 8 billion including the embedding and output layers (Key architectural details).
- It accepts text and images as input and returns text, and its context window is 256k tokens (Key architectural details; the summary card of the page).
- The announcement claims a 40% reduction in end-to-end completion time in a latency-optimized setup and three times as many requests per second in a throughput-optimized setup, compared with Mistral Small 3 (opening paragraphs and Performance highlights).

## Limits

- The announcement gives no number of layers, width, attention heads, head dimension, feed-forward width, vocabulary, training tokens, optimizer, learning-rate schedule, batch size or training precision; those numbers are read from the configuration file of the released weights.
- It states a 256k context window, while the configuration of the released weights sets the longest position to 1,048,576 tokens through a YaRN extension of the rotary position encoding.
- It gives no post-training recipe and no description of the pretraining data; the comparison with GPT-OSS 120B and the Qwen models is given in a figure and in a sentence of prose, and the announcement states no table of scores.
