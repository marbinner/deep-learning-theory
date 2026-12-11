---
type: paper
title: "Phi-3.5-MoE-instruct model card"
authors: [Microsoft]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/microsoft/Phi-3.5-MoE-instruct
summary: "The model card of Phi-3.5-MoE-instruct, with its 16x3.8B parameters and 6.6 billion active, 4.9 trillion training tokens, three post-training stages, 128K context, release date and MIT licence."
review: draft
---

## What it shows

- Phi-3.5-MoE is a lightweight open model built on the datasets used for Phi-3, with synthetic data and filtered public documents, multilingual support and a 128K-token context length (Model Summary).
- The model has 16 x 3.8B parameters with 6.6B active parameters when using 2 experts, a mixture-of-experts decoder-only Transformer with a vocabulary of 32,064 tokens (Training, Model).
- It was trained on 4.9 trillion tokens, including 10% multilingual data, from filtered public documents, synthetic textbook-like data and high-quality chat-format supervised data; training took 23 days on 512 H100-80G GPUs between April and August 2024 (Training).
- The model underwent supervised fine-tuning, proximal policy optimization and direct preference optimization (Model Summary).
- The release date is August 2024 and the weights are licensed under the MIT licence (Training; License).

## Limits

- The card gives no layer count, width, attention-head count, key-value-head count, feed-forward width or head dimension; those are read from the published configuration file.
- The card gives no optimizer, learning-rate schedule, batch size or training precision.
- The card reports benchmark scores and describes the data only in summary form; the detailed data description is deferred to the Phi-3 technical report.
