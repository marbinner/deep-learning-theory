---
type: paper
title: "Mistral Medium 3.5 128B"
authors: [Mistral]
year: 2026
venue: "Hugging Face model card"
url: "https://huggingface.co/mistralai/Mistral-Medium-3.5-128B"
aliases: [Mistral Medium 3.5 model card]
summary: The model card of Mistral Medium 3.5, a dense 128B multimodal model with a 256k context window, its licence, its inputs and outputs, and the address of its configuration file.
review: draft
---

The model card is published by Mistral AI on Hugging Face and is not on arXiv. The `url` above is the address of the card; the configuration file, `params.json` and the safetensors index that the entry reads are the files of the same repository. The tool does not read a Hugging Face page, so the passages taken from the card were copied by hand.

## What it shows

- Mistral Medium 3.5 is Mistral AI's first flagship merged model, a dense 128B model with a 256k context window that handles instruction-following, reasoning and coding in a single set of weights; it replaces Mistral Medium 3.1 and Magistral in Le Chat and Devstral 2 in Vibe (header).
- The model takes both text and images as input and produces text, and reasoning effort is set per request to no reasoning or to high reasoning (Key Features; Recommended Settings).
- The vision encoder was trained from scratch to handle variable image sizes and aspect ratios (header).
- The weights are released under a Modified MIT License (License).
- The repository holds the configuration file `config.json`, the parameter file `params.json` and the safetensors index, from which the entry reads the architecture and the parameter count.

## Limits

- The card gives no number of layers, width, attention heads, feed-forward width, vocabulary or context length beyond the 256k context window; those are read from the configuration file of the released weights.
- It gives no number of pretraining tokens, no pretraining data, no optimizer, no learning-rate schedule, no batch size and no training precision.
- It names no method of post-training: it says that the model is a merged model and does not say how the merge was made.
