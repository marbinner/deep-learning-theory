---
type: paper
title: "GLM-4-9B model card"
authors: [Z.ai]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/zai-org/glm-4-9b
summary: The model card of the released GLM-4-9B weights, with the 8K context of the base checkpoint, the 128K and 1M contexts of the chat models, the glm-4 licence and the 9-billion-parameter size.
review: draft
---

## What it shows

- States that GLM-4-9B is the open version of the GLM-4 series and that it outperforms Llama-3-8B on benchmarks of semantics, mathematics, reasoning, code and knowledge (Model card).
- Gives the benchmark scores of the base model on MMLU, C-Eval, GPQA, GSM8K, MATH and HumanEval (Model card, table).
- States that GLM-4-9B-Chat supports multi-turn dialogue, web browsing, code execution, user-defined function calls and a context of up to 128K tokens, with 26 languages, and that GLM-4-9B-Chat-1M extends the context to 1M tokens (Model card).
- States that the repository holds the base version of GLM-4-9B and that it supports a context of 8K tokens (Model card).
- Gives the licence of the weights as `glm-4`, with the licence file in the repository (Model card; repository metadata).
- The repository's metadata records 9,399,951,392 parameters in bfloat16 and gives 2024-06-04 as the date the repository was created (Repository record).

## Limits

- The card gives no layer count, width, feed-forward width, head count, vocabulary size, number of training tokens or optimizer; those are read from the technical report and the configuration file of the released weights.
- The parameter count of the repository includes the embedding and output matrices, and the card writes the size only as 9B.
