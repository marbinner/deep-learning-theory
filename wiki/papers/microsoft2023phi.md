---
type: paper
title: "Phi-2 model card"
authors: [Microsoft]
year: 2023
venue: "Hugging Face model card"
url: https://huggingface.co/microsoft/phi-2
summary: "The model card of Phi-2, with its 2.7 billion parameters, 2048-token context, 1.4T training tokens from synthetic and filtered web data, 96 A100-80G GPUs and MIT licence."
review: draft
---

## What it shows

- Phi-2 is a Transformer with 2.7 billion parameters, trained on the data sources of Phi-1.5 augmented with NLP synthetic texts and filtered websites, and it has not been fine-tuned with reinforcement learning from human feedback (Model Summary).
- It is a Transformer-based model with a next-word prediction objective and a context length of 2048 tokens (Training, Model).
- Its data are 250B tokens, a combination of NLP synthetic data created by AOAI GPT-3.5 and filtered web data from Falcon RefinedWeb and SlimPajama assessed by AOAI GPT-4; training used 1.4T tokens on 96 A100-80G GPUs for 14 days (Training, Model).
- The model is licensed under the MIT licence (License).

## Limits

- The card gives no layer count, width, attention-head count, key-value-head count, feed-forward width, head dimension or vocabulary; those are read from the published configuration file of the released weights.
- The card gives no optimizer, learning-rate schedule, batch size or training precision.
- It reports benchmark scores only in summary form and refers to the data summary card for the composition of the data.
