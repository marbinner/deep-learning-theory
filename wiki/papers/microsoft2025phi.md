---
type: paper
title: "Phi-4-mini-instruct model card"
authors: [Microsoft]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/microsoft/Phi-4-mini-instruct
summary: "The model card of Phi-4-mini-instruct, with its 3.8B parameters, dense decoder-only architecture, 200K vocabulary, grouped-query attention, shared embeddings, 5T training tokens, 128K context, February 2025 release and MIT licence."
review: draft
---

## What it shows

- Phi-4-mini-instruct is a lightweight open model built upon synthetic data and filtered publicly available websites, with a focus on high-quality, reasoning dense data; it belongs to the Phi-4 model family and supports a 128K token context length (Model Summary).
- The model has 3.8B parameters and is a dense decoder-only Transformer; compared with Phi-3.5-mini the major changes are the 200K vocabulary, grouped-query attention and shared input and output embedding (Training, Model).
- It was trained on 5 trillion tokens — publicly available documents filtered for quality, selected high-quality educational data and code, newly created synthetic "textbook-like" data, and high-quality chat-format supervised data — on 512 A100-80G GPUs for 21 days between November and December 2024, with a data cutoff of June 2024 (Training; Training Datasets).
- The model underwent supervised fine-tuning and direct preference optimization to support precise instruction adherence and robust safety measures (Model Summary).
- The release date is February 2025 and the model is licensed under the MIT licence (Training; License).

## Limits

- The card gives no layer count, width, attention-head count, key-value-head count, feed-forward width or head dimension; those are read from the published configuration file.
- The card gives no optimizer, learning-rate schedule, batch size or training precision.
- The card describes the training data only in summary form and defers the details to the Phi-4-Mini technical report.