---
type: paper
title: "Model card for Mathstral-7B-v0.1"
authors: [Mistral AI]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Mathstral-7B-v0.1
aliases: ["Mathstral model card", "Mathstral-7B-v0.1 card", "mathstralcard"]
summary: "The model card of Mathstral-7B-v0.1, the open-weight model of mathematical and scientific tasks that Mistral AI built on Mistral 7B: its Apache 2.0 licence and its benchmark scores."
review: draft
---

## What it shows

- Describes Mathstral 7B as a model specializing in mathematical and scientific tasks, based on Mistral 7B, and points to the official blog post (opening line).
- States the licence as apache-2.0 (licence line).
- Gives the usage in mistral-inference and in the transformers library, with a chat template that wraps the user turn in [INST] ... [/INST] (Installation; Download; Usage in transformers).
- Reports the scores of Mathstral 7B and of open-weight models of the similar size on MATH, GSM8K (8-shot), Odyssey Math maj@16, GRE Math maj@16, AMC 2023 maj@16 and AIME 2024 maj@16: 56.6 on MATH and 77.1 on GSM8K for Mathstral 7B, against 44.4 and 80.6 for DeepSeek Math 7B, 28.4 and 75.4 for Llama3 8B, 50.2 and 48.8 for GLM4 9B, 56.8 and 32.7 for QWen2 7B and 48.3 and 69.5 for Gemma2 9B (Evaluation).
- Reports that Mathstral 7B scores 2/30 on AIME 2024 maj@16, the same as QWen2 7B (Evaluation).
- Lists the Mistral AI Team (The Mistral AI Team).

## Limits

- The card gives the parameter count only as 7B; the exact count is the one that Hugging Face reports for the safetensors of the repository.
- It gives no number of layers, widths, attention heads, key-value heads, head dimension, vocabulary size or context length; those numbers are read from the configuration file of the same repository.
- It gives no pretraining token count, no optimizer, no schedule, no batch size and no training precision, and no post-training recipe beyond the model's being based on Mistral 7B.