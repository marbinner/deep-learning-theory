---
type: paper
title: "Mistral Large 3 675B Instruct 2512"
authors: [Mistral AI]
year: 2025
aliases: ["Mistral Large 3 model card"]
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Mistral-Large-3-675B-Instruct-2512
summary: The model card of the released Mistral Large 3 instruct weights, with the parameter counts, the two components of the model, the licence and the context window.
review: draft
---

## What it shows

- Mistral Large 3 is a multimodal granular mixture-of-experts model with 41B active parameters and 675B total parameters, trained from the ground up on 3000 H200 GPUs.
- It consists of a granular mixture-of-experts language model with 673B parameters and 39B active, and a 2.5B vision encoder.
- The instruct weights are released in FP8 under the Apache 2.0 licence, with BF16 and NVFP4 checkpoints also published.
- The context window is 256k tokens, and the model takes text and images.
- The release is announced in [[mistral2025introducing|Mistral AI's announcement of the Mistral 3 family]].

## Limits

- The card gives no layer count, width, head count, expert count, vocabulary, number of training tokens, optimizer, schedule, batch size or training precision; those that are given in this wiki come from the configuration file of the released weights.
- It gives no release day, and the date comes from the announcement of the Mistral 3 family.
- It names no activation, normalization, routing rule or post-training method beyond instruction fine-tuning.
