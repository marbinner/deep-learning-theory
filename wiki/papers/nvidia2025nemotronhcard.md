---
type: paper
title: "NVIDIA-Nemotron-H-56B-Base-8K"
aliases: ["NVIDIA Nemotron-H-56B-Base-8K model card"]
authors: ["NVIDIA"]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/nvidia/Nemotron-H-56B-Base-8K
summary: "The model card of NVIDIA's Nemotron-H-56B-Base-8K, with its release date, licence, architecture, context length and parameter count."
review: draft
---

## What it shows

- Nemotron-H-56B-Base-8K is an NVIDIA large language model, a completion model for a piece of text, with a hybrid architecture that consists primarily of Mamba-2 and MLP layers combined with ten attention layers, and a context length of 8K (Model Overview).
- The model was released on 4/14/2025 (release date), under the NVIDIA Internal Scientific Research and Development Model License, for research and development only.
- The model takes text as input and returns text, supports ten languages (German, Spanish, French, Italian, Korean, Portuguese, Russian, Japanese, Chinese and English), has 56 billion parameters, and is released as BF16 safetensors (Input, Output, Model Architecture, Files).
- The training corpus is English and multilingual text and code over document types such as webpages, dialogue, articles and other written materials, improved with synthetic data, and spans domains including legal, math, science and finance (Training & Testing Datasets).
- The card points to the technical report, arXiv:2504.03624, for the model architecture, training and evaluation (References).

## Limits

- The card rounds the parameter count to 56 billion; the released safetensors index gives 56,324,350,464 parameters in all.
- It gives no vocabulary, head dimension, number of layers or training-token count; those are read from the technical report and the published configuration file.
- It is the developer's card, with the developer's evaluations, not an independent account.