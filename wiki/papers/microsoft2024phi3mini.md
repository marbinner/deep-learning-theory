---
type: paper
title: "Phi-3-mini-4k-instruct model card"
authors: [Microsoft]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/microsoft/Phi-3-mini-4k-instruct
summary: "Microsoft's model card of Phi-3-mini-4k-instruct, with its 3.8-billion-parameter dense decoder-only architecture, 4K context, 4.9-trillion-token June 2024 update, SFT and DPO post-training, release dates and MIT licence."
review: draft
---

## What it shows

- Phi-3-Mini-4K-Instruct is a 3.8-billion-parameter dense decoder-only Transformer with a 4K-token context, trained on the Phi-3 datasets of synthetic and filtered public web data (Model Summary; Training).
- The model was post-trained with supervised fine-tuning and direct preference optimization (Model Summary; Training).
- The card gives 512 H100-80G GPUs, 10 days of training, 4.9 trillion training tokens, training between May and June 2024, and a June 2024 release date for the current update (Training).
- The weights are licensed under the MIT licence, and the vocabulary has 32,064 tokens (License; Tokenizer).
- The card says that the current release is an update over the original instruction-tuned Phi-3-mini release, with additional post-training data (Release Notes).

## Limits

- The card gives no layer count, width, attention-head count, key-value-head count, feed-forward width or head dimension; those are read from the published configuration file.
- The card gives no optimizer, learning-rate schedule, batch size or training precision.
- The 4.9 trillion tokens and the June 2024 date are those of the current update; the technical report defines the April 2024 model as trained on 3.3 trillion tokens.
