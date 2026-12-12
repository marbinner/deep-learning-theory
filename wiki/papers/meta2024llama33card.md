---
type: paper
title: "Llama 3.3 model card"
authors: [Meta]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/meta-llama/Llama-3.3-70B-Instruct"
aliases: ["Llama 3.3 model card"]
summary: The model card of the instruction-tuned Llama 3.3 70B release, with its release date, licence, input and output modalities, context length, pretraining token count and post-training methods.
review: draft
---

## What it shows

- The Meta Llama 3.3 multilingual large language model is an instruction-tuned generative model of 70B parameters that takes multilingual text and returns multilingual text and code (Model Information).
- It is an auto-regressive language model that uses an optimized transformer architecture, and all of its versions use grouped-query attention; the tuned model is aligned by supervised fine-tuning and reinforcement learning with human feedback (Model Information).
- The 70B Instruct version was released on 6 December 2024 under the Llama 3.3 Community License Agreement (Model Release Date; License).
- The card gives a context length of 128k tokens, a pretraining token count of 15T+, a knowledge cutoff of December 2023 and eight supported languages (Model Information).
- The pretraining data is a new mix of publicly available online data, and the fine-tuning data include publicly available instruction datasets and over 25 million synthetically generated examples (Model Information; Training Data).
- The model tree of the page names `meta-llama/Llama-3.1-70B` as the base model of this release.

## Limits

- The card gives the parameter count only as 70B and does not tabulate the number of layers, the width, the feed-forward width, the attention heads, the key-value heads, the head dimension, the vocabulary size or whether the embeddings are tied; those are read from the configuration file of the released weights.
- It gives no optimizer, learning-rate schedule, batch size or training precision, and it does not state whether the model predicts more than the next token.
- It states no query-key normalization, no placement of the normalization relative to each block, and no residual connection by name.
- The card names reinforcement learning with human feedback without naming the reinforcement-learning algorithm that it uses.
