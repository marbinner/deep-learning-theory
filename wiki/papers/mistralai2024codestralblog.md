---
type: paper
title: "Codestral"
authors: [Mistral team]
year: 2024
venue: "Mistral AI blog"
url: https://mistral.ai/news/codestral/
aliases: ["Codestral announcement", "Codestral 22B announcement"]
summary: "Mistral AI's announcement of Codestral, dated 29 May 2024: its first code model, a 22B open-weight model trained on 80+ programming languages, released under the Mistral AI Non-Production License with a 32k-token context."
review: draft
---

## What it shows

- Codestral was announced on 29 May 2024 as Mistral AI's first code model, an open-weight generative model designed for code generation (opening paragraphs).
- It is trained on a diverse dataset of 80+ programming languages, including Python, Java, C, C++, JavaScript and Bash (A model fluent in 80+ programming languages).
- It is a 22B model with a context window of 32k tokens, which the announcement's figure 1 gives as larger than the 4k, 8k and 16k windows of the competitors, and with which Codestral outperforms all other models in RepoBench, a long-range eval for code generation (Setting the Bar for Code Generation Performance, figure 1).
- It completes coding functions, writes tests and completes partial code through a fill-in-the-middle mechanism, and is offered through a shared instruction and completion API endpoint (opening paragraphs).
- It is licensed under the Mistral AI Non-Production License (MNPL), which permits research and testing, with commercial licenses available on demand; the weights can be downloaded on Hugging Face (Download and test Codestral).

## Limits

- The announcement gives no number of layers, width, attention heads, head dimension, feed-forward width, vocabulary, training tokens, optimizer, learning-rate schedule, batch size or training precision, and no technical report accompanies it.
- It does not state the post-training recipe beyond the instruct and fill-in-the-middle routes, and names no base model that the code model was initialized from.
