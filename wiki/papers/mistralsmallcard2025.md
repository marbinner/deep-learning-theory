---
type: paper
title: "Model Card for Mistral-Small-3.1-24B-Instruct-2503"
authors: ["Mistral AI"]
year: 2025
venue: "Hugging Face model card"
url: https://huggingface.co/mistralai/Mistral-Small-3.1-24B-Instruct-2503
aliases: ["Mistral Small 3.1 model card"]
summary: The model card of Mistral Small 3.1 Instruct, with the model's size, its vision and long-context capabilities, its licence and the Tekken tokenizer's vocabulary.
review: draft
---

## What it shows

- Describes Mistral Small 3.1 (2503) as building on Mistral Small 3 (2501), adding vision understanding and long-context capabilities up to 128k tokens, with 24 billion parameters.
- Says that the Instruct checkpoint is an instruction-finetuned version of the base model, Mistral-Small-3.1-24B-Base-2503, and that the model is released under the Apache 2.0 licence.
- Gives the tokenizer as a Tekken tokenizer with a 131k vocabulary and the context window as 128k tokens, and lists the languages the model supports.
- Reports pretraining and instruction evaluations for the text, vision, multilingual and long-context benchmarks in its tables.

## Limits

- The card gives no number of layers, width, attention heads or feed-forward width, no training data, no number of training tokens and no optimization settings; the architecture is read from the configuration file of the released weights, and the rest is not disclosed.
- Its benchmark numbers are those of its own evaluation harness where other providers did not publish them, and it says so.
