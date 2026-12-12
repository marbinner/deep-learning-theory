---
type: paper
title: "Llama 3 Model Card"
authors: ["AI@Meta"]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/meta-llama/Meta-Llama-3-70B"
summary: The model card of the April 2024 Llama 3 release, with its release date, licence, text modalities, context length, pretraining token count, data cutoff and description of the architecture.
aliases: ["Llama 3 model card"]
review: draft
---

## What it shows

- Llama 3 is a family of auto-regressive language models in 8B and 70B sizes, in pretrained and instruction-tuned variants, which take text only and generate text and code (Model Details).
- The family was pretrained on over 15 trillion tokens of data from publicly available sources, with a knowledge cutoff of March 2023 for the 8B model and December 2023 for the 70B model, and neither the pretraining nor the fine-tuning data includes Meta user data (Training Data).
- Both sizes use grouped-query attention (GQA), have a context length of 8K tokens, and are released on 18 April 2024 under a custom commercial licence, the Meta Llama 3 Community License (Model Details).
- The instruction-tuned versions are optimized for dialogue with supervised fine-tuning (SFT) and reinforcement learning with human feedback (RLHF), and the fine-tuning data include publicly available instruction datasets and over 10M human-annotated examples (Model Details; Training Data).

## Limits

- The card gives the parameter counts only as 8B and 70B, and gives no number of layers, width, feed-forward width, attention heads, key-value heads, vocabulary size or head dimension; those are read from the configuration file of the released weights.
- The card states no optimizer, learning-rate schedule, batch size or training precision for pretraining, and no post-training algorithm beyond the names SFT and RLHF.
