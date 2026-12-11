---
type: paper
title: "Granite-4.0-H-Small model card"
authors: ["Granite Team, IBM"]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/ibm-granite/granite-4.0-h-small
summary: The model card of the instruct model Granite-4.0-H-Small, with the instruction data and the stages of its post-training, its release date and its licence.
aliases: ["Granite 4.0 H-Small instruct model card"]
review: draft
---

## What it shows

- Granite-4.0-H-Small is a 32-billion-parameter long-context instruct model finetuned from Granite-4.0-H-Small-Base on open source instruction datasets with permissive licences and internally collected synthetic datasets.
- Its post-training combines supervised finetuning, model alignment using reinforcement learning and model merging, with a structured chat format.
- The weights are released under the Apache 2.0 licence on October 2nd, 2025, and the model handles English, German, Spanish, French, Japanese, Portuguese, Arabic, Czech, Italian, Korean, Dutch and Chinese.

## Limits

- The card does not say which reinforcement-learning algorithm aligns the model, how many instruction examples were used, or the size of the model-merging step.
- It gives the architecture only as a table shared with the other Granite 4.0 models and does not repeat the pretraining token count of the base model card.
