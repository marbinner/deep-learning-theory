---
type: paper
title: "DeepSeek-Coder 33B model card"
authors: [DeepSeek-AI]
year: 2023
venue: "Hugging Face model card"
url: "https://huggingface.co/deepseek-ai/deepseek-coder-33b-base"
aliases: ["DeepSeek-Coder 33B model card"]
summary: The model card of the base DeepSeek-Coder 33B release, with its licence, its 33-billion-parameter grouped-query model and its 2-trillion-token training, and the published configuration file of the weights.
review: draft
---

## What it shows

- The repository holds deepseek-coder-33b-base, a 33B-parameter model with Grouped-Query Attention trained on 2 trillion tokens (the model summary).
- DeepSeek Coder is a series of code language models, each trained from scratch on 2T tokens, 87% code and 13% natural language in English and Chinese, with a 16K window and a fill-in-the-blank task (the introduction).
- The release is offered in sizes of 1.3B, 5.7B, 6.7B and 33B (the introduction).
- The use of the model is subject to the DeepSeek License Agreement, version 1.0 of 23 October 2023, while the code repository is under the MIT licence (the licence section and the LICENSE file).
- The file listing of the release counts 33,342,991,360 parameters in BF16 safetensors (the Safetensors section of the page).

## Limits

- The card gives the parameter count only as 33B and does not tabulate the layers, widths, heads or vocabulary; those are read from the configuration file of the release at `config.json`.
- It gives no release date, optimizer, learning-rate schedule, batch size or training precision.
- It gives the data only as 87% code and 13% natural language and does not repeat the 10% and 3% split of the report.
