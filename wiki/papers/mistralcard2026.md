---
type: paper
title: "Mistral Small 4 119B A6B"
authors: [Mistral AI]
year: 2026
venue: "Hugging Face model card"
url: "https://huggingface.co/mistralai/Mistral-Small-4-119B-2603"
summary: The model card of the released weights of Mistral Small 4, with its parameter counts, its mixture-of-experts sizes, its multimodal input, its context length and its licence.
review: draft
---

## What it shows

- The repository `mistralai/Mistral-Small-4-119B-2603` holds the released weights of Mistral Small 4, under the Apache 2.0 licence (repository header and License).
- The model card states a mixture of experts with 128 experts and 4 active per token, 119 billion parameters in all and 6.5 billion activated per token, a context length of 256k tokens, and text and image input with text output (Key Features).
- It describes the model as a hybrid instruction and reasoning model that unifies the Instruct, Reasoning (formerly Magistral) and Devstral families, with a per-request `reasoning_effort` that switches reasoning on or off (opening paragraphs and Recommended Settings).
- The recommended vLLM command serves the model with `--attention-backend FLASH_ATTN_MLA`, and the released weights are given in BF16 and FP8 E4M3 (Serve the Model; repository header).
- The repository also holds the configuration file `config.json` and the parameter file `params.json`, from which the architectural numbers of the released weights are read (the repository).

## Limits

- The card gives no number of layers, width, attention heads, head dimension, feed-forward width, vocabulary, training tokens, pretraining data, optimizer, schedule, batch size, precision of training or post-training recipe.
- It states a 256k context window, while the configuration file sets the longest position to 1,048,576 tokens; the card does not explain the difference.
- It states 6.5 billion activated parameters, while the announcement of the model states 6 billion, or 8 billion including the embedding and output layers.
