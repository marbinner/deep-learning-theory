---
type: paper
title: "Model Card for Codestral-22B-v0.1"
authors: [Mistral AI]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Codestral-22B-v0.1
aliases: ["Codestral 22B model card", "Codestral-22B-v0.1 card"]
summary: "The model card of Codestral-22B-v0.1, the weights of Mistral AI's Codestral released on 29 May 2024: the training languages, the instruct and fill-in-the-middle routes, the licence and the team."
review: draft
---

## What it shows

- Describes Codestral-22B-v0.1 as trained on a diverse dataset of 80+ programming languages, including Python, Java, C, C++, JavaScript and Bash, and links to the announcement blogpost.
- Says the model can be queried as instruct, to answer questions about a code snippet or generate code following indications, and as Fill in the Middle (FIM), to predict the middle tokens between a prefix and a suffix.
- Says the model has no moderation mechanisms, and is released under the `MNLP-0.1` licence, the Mistral AI Non-Production License.
- Lists the Mistral AI Team as the team behind the model, and gives usage through `mistral_inference` and `transformers`.

## Limits

- The card gives no number of layers, width, attention heads or feed-forward width; those numbers are read from the configuration files of the released weights, `params.json` and `config.json`.
- It gives no training tokens, no optimizer, no schedule, no batch size and no precision of training, and no post-training recipe; the `torch_dtype` of the configuration is the format of the released weights.
