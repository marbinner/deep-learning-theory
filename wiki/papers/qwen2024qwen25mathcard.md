---
type: paper
title: "Qwen2.5-Math-72B model card"
authors: [Qwen Team]
year: 2024
venue: "Hugging Face model card"
url: "https://huggingface.co/Qwen/Qwen2.5-Math-72B"
aliases: ["Qwen2.5-Math-72B model card"]
summary: The model card of Qwen2.5-Math-72B, with its parameter count, its configuration, its tokenizer and its licence.
review: draft
---

## What it shows

- The card records the released checkpoint `Qwen/Qwen2.5-Math-72B`, whose front matter names `base_model: Qwen/Qwen2.5-72B`, with its weights in the repository.
- The safetensors record counts 72,706,203,648 parameters in bfloat16, which the model's name and the technical report round to 72B and the card's badge to 73B.
- The weights are released under the Qwen licence: the card's front matter names `license_name: qwen` and links the licence file, the Qwen LICENSE Agreement of 19 September 2024.
- The configuration file of the released weights gives the architectural numbers: a hidden size of 8,192, 80 layers, 64 query heads and 8 key and value heads, an intermediate size of 29,568, a maximum of 4,096 positions, a rotary base of 10,000 and untied input and output embeddings.
- The tokenizer of the released weights holds 151,643 regular tokens plus 22 added special tokens, ids 151,643 to 151,664, 151,665 in all, while the configuration's `vocab_size` is the padded 152,064.
- The safetensors index records the architecture of the released weights: query, key and value projections with biases, output, gate, up and down projections, a normalization before each sub-block and a separate output embedding.

## Limits

- The card gives no number of pretraining tokens, no optimizer, learning-rate schedule, batch size or training precision; those come from the technical report or are left empty.
- It describes the base checkpoint and reports no post-training of the instruction-tuned model, which is a separate checkpoint with its own card.
- It gives no release date; the Hugging Face record of the repository gives 2024-09-16 as the date it was created and the weights were uploaded the same day.