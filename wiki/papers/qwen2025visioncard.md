---
type: paper
title: "Qwen2.5-VL-72B-Instruct model card"
authors: [Qwen Team]
year: 2025
venue: "Hugging Face model card"
url: "https://huggingface.co/Qwen/Qwen2.5-VL-72B-Instruct"
aliases: ["Qwen2.5-VL-72B-Instruct model card", "qwenvisioncard"]
summary: The model card of Qwen2.5-VL-72B-Instruct, the instruction-tuned 72B vision-language model, with its licence, its parameter count, its context setting and its benchmark scores.
review: draft
---

## What it shows

- The repository contains the instruction-tuned 72B Qwen2.5-VL model, one of three sizes of 3B, 7B and 72B parameters (Introduction).
- The weights are released under the Qwen licence (`license_name: qwen`) (the card's metadata).
- The model has 73B parameters in all, stored in bfloat16 (the model page's size and tensor type).
- The card's citation block gives the release as January 2025 (Citation).
- The current configuration file is set for a context length of up to 32,768 tokens, and YaRN is used for inputs beyond 32,768 tokens (Processing Long Texts).
- The 72B model scores 70.2 on MMMU, 51.1 on MMMU-Pro, 74.8 on MathVista, 96.4 on DocVQA, 73.3 on Video-MME without subtitles and 87.1 on ScreenSpot (the image, video and agent benchmark tables).

## Limits

- The card gives no number of layers, width, feed-forward width, head count, vocabulary or vision-encoder size; those are read from the configuration file of the released weights.
- It gives no pretraining token count, optimizer, learning-rate schedule, batch size or training precision.
- It gives no release date beyond the month in its citation block.
