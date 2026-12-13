---
type: paper
title: "Phi-3-medium-4k-instruct model card"
authors: [Microsoft]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/microsoft/Phi-3-medium-4k-instruct
summary: "Microsoft's model card of Phi-3-medium-4k-instruct, with its 14-billion-parameter dense decoder-only architecture, 4K context, 4.8-trillion-token training data, SFT and DPO post-training, the May 2024 release date and the MIT licence."
review: draft
---

## What it shows

- Phi-3-Medium-4K-Instruct is a 14-billion-parameter dense decoder-only Transformer with a 4K-token context, one of two variants of the Medium version of the Phi-3 family, the other the 128K one (Model Summary; Training).
- The model was trained on 4.8 trillion tokens, including 10% multilingual, of publicly available documents filtered for quality, selected high-quality educational data, code, newly created synthetic textbook-like data and high-quality chat-format supervised data (Training; Datasets).
- The card gives 512 H100-80G GPUs, 42 days of training, training between February and April 2024, and a release date of May 21, 2024 for the model weights (Training).
- The model is fine-tuned with supervised fine-tuning and direct preference optimization, and its tokenizer supports a vocabulary of up to 32,064 tokens (Training; Tokenizer).
- The weights are licensed under the MIT licence (License).

## Limits

- The card gives no layer count, width, attention-head count, key-value-head count, feed-forward width or head dimension; those are read from the published configuration file.
- The card gives no optimizer, learning-rate schedule, batch size or training precision.
- The report defines the model's architecture and data with phi-3-mini's and gives the 40 heads, 40 layers and 5120 embedding dimension (abdin2024phi); the card gives the training totals of the released weights.
