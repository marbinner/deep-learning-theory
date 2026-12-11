---
type: paper
title: "Gemma 3n model card"
authors: [Gemma Team]
year: 2025
aliases: [gemma3nmodelcard, Gemma 3n model card]
venue: "Hugging Face model card"
url: "https://huggingface.co/google/gemma-3n-E4B"
summary: The model card of Gemma 3n E4B, with the released model's raw parameter count, its multimodal inputs, its training data, its context length and its licence.
review: draft
---

## What it shows

- The repository is the launch version of Gemma 3n E4B, which takes text, audio, images and video as input and generates text; the raw parameter count of the model is 8B, while offloading low-utilization matrices lets it run with the memory footprint of a traditional 4B model (repository header; Description).
- Gemma 3n is a family of open models for low-resource devices, with open weights for pre-trained and instruction-tuned variants, trained on data in over 140 spoken languages (Description).
- Gemma 3n models use selective parameter activation, and operate at an effective size of 2B and 4B parameters, lower than the total number of parameters they contain (Description).
- The E4B model is a MatFormer that contains an E2B sub-model, and custom sizes between the two can be extracted by Mix-and-Match (repository header).
- The training data are web documents, code, mathematics, images and audio, about 11 trillion tokens in all, with a knowledge cutoff of June 2024 (Training Dataset).
- The input context is 32K tokens; images are normalized to 256x256, 512x512 or 768x768 and encoded to 256 tokens each, and audio is encoded to 6.25 tokens per second (Inputs and outputs).
- The weights are released under the Gemma Terms of Use; the card's Authors field names Google DeepMind, and its citation block gives Gemma Team (Terms of Use; Authors; Citation).

## Limits

- The card gives no number of layers, width, attention heads, feed-forward width, vocabulary, optimizer, learning-rate schedule, batch size or training precision; the architectural numbers of the released weights are read from its configuration file (the official repository is gated, so the public mirror `unsloth/gemma-3n-E4B` was read).
- The card reports benchmark scores but no training compute, and it does not say which parts of the training data were used for which modality.
- It reports benchmark scores for the instruction-tuned variants but gives no post-training recipe.
