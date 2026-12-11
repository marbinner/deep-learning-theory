---
type: paper
title: "ERNIE-4.5-300B-A47B"
aliases: ["ERNIE-4.5-300B-A47B model card"]
authors: [Baidu]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/baidu/ERNIE-4.5-300B-A47B-PT
summary: The model card of the post-trained ERNIE-4.5-300B-A47B, with the model's configuration, its licence and the citation of its technical report.
review: draft
---

## What it shows

- ERNIE-4.5-300B-A47B is a text mixture-of-experts post-trained model with 300B total parameters and 47B activated parameters for each token, 54 layers, 64 query heads and 8 key and value heads, 64 text experts of which 8 act on a token, and a context length of 131072 tokens.
- The card gives the configuration of the released weights: 54 layers, 64 query heads, 8 key and value heads, 64 text experts with 8 activated, a context length of 131072, and text as the only modality.
- The weights are released under the Apache 2.0 licence, in PaddlePaddle and in PyTorch form.
- The card names the technical report as the citation of the model.

## Limits

- The card gives no number of pre-training tokens, no optimizer, no schedule and no description of the feed-forward or normalization layers.
- The card's table repeats the vision experts of the multimodal models, which the text-only model does not have.
