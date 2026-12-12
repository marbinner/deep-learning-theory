---
type: paper
title: "Devstral Small | Mistral AI"
authors: ["Mistral AI"]
year: 2025
venue: "Hugging Face model card"
url: "https://huggingface.co/mistralai/Devstral-Small-2505"
aliases: ["Devstral Small model card", "Devstral-Small-2505 card"]
summary: "The model card of the released weights of Devstral Small: an agentic LLM for software engineering tasks built with All Hands AI, finetuned from Mistral-Small-3.1, with a 128k context, the Tekken tokenizer and the Apache 2.0 licence."
review: draft
---

## What it shows

- The repository `mistralai/Devstral-Small-2505` holds the released weights of Devstral Small under the Apache 2.0 licence, in BF16, with 24 billion parameters (repository header and Model size).
- The card describes Devstral as an agentic LLM for software engineering tasks built under a collaboration between Mistral AI and All Hands AI, which excels at using tools to explore codebases and edit multiple files, and reports a score of 46.8% on SWE-Bench Verified with the OpenHands scaffold (Devstral Small 1.0; Benchmark Results).
- It says the model is finetuned from Mistral-Small-3.1 and has a long context window of up to 128k tokens; as a coding agent it is text-only, and before fine-tuning from Mistral-Small-3.1 the vision encoder was removed (Devstral Small 1.0).
- Its key features give the compact size of 24 billion parameters, the Apache 2.0 licence, the 128k context window and the Tekken tokenizer with a 131k vocabulary size (Key Features).

## Limits

- The card gives no number of layers, width, attention heads, head dimension, feed-forward width or context length beyond the 128k; those numbers are read from the configuration file `config.json` of the repository.
- It gives no number of training tokens, no pretraining data, no optimizer, schedule, batch size or training precision, and no post-training recipe beyond the fine-tuning from Mistral-Small-3.1.
