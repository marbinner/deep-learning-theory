---
type: paper
title: "Seed-OSS Open-Source Models"
authors: [ByteDance Seed Team]
year: 2025
venue: "Hugging Face model card"
url: "https://huggingface.co/ByteDance-Seed/Seed-OSS-36B-Instruct"
summary: The model card of the Seed-OSS-36B models, with their architecture, release date, licence, pretraining tokens, thinking budget and post-training.
review: draft
---

## What it shows

- Seed-OSS is a series of open-source large language models of ByteDance's Seed Team, released on 20 August 2025 under the Apache 2.0 licence as `Seed-OSS-36B-Base`, `Seed-OSS-36B-Base-woSyn` and `Seed-OSS-36B-Instruct` (Introduction; News; `MODEL_CARD.md`, Model Details).
- The architecture is a causal language model with RoPE, grouped-query attention, RMSNorm and SwiGLU; the model summary gives 36B parameters, 64 layers, 80 query heads, 8 key heads and 8 value heads, a head size of 128, a hidden size of 5120, a vocabulary of 155K, a context length of 512K and a RoPE base frequency of 1e7 (Introduction; Model Summary).
- The models are pretrained on 12 trillion tokens with a knowledge cutoff of 07/2024, from publicly available internet data, purchased data and data generated in-house, filtered for duplication, PII, quality, CSAM and toxic content (`MODEL_CARD.md`, Training Data and Content Safety Measures).
- Safety training is run during the supervised fine-tuning and the reinforcement learning from human feedback (RLHF/PPO) stages (`MODEL_CARD.md`, Content Safety Measures).
- The instruct checkpoint takes a user-set thinking budget: it reasons inside a thinking block, reflects periodically on the budget it has used and has left, is instructed to answer directly when the budget is 0, and has been extensively trained on budgets that are multiples of 512 (Key Features; Thinking Budget).
- The released checkpoint holds 36,151,104,512 parameters in bfloat16, from the safetensors record of the model repository; the card rounds the number to 36B.

## Limits

The repository announces a technical report as "coming soon" and gives none, so the card is the only description of the model. The card does not disclose the optimizer, the learning-rate schedule, the batch size or the number format of pretraining, how the normalization is placed, whether queries and keys are normalized, or how the blocks are connected.
