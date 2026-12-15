---
type: paper
title: "Model Card for Cohere Labs Command R7B"
aliases: ["c4ai-command-r7b-12-2024 model card", "Command R7B model card (December 2024)"]
authors: ["Cohere", "Cohere Labs"]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/CohereLabs/c4ai-command-r7b-12-2024
summary: The model card of Command R7B, Cohere's open-weights 7-billion-parameter language model of December 2024, with its licence, context length, 23 languages and its training for retrieval-augmented generation and tool use.
review: draft
---

The model card is the README of the Hugging Face repository `CohereLabs/c4ai-command-r7b-12-2024`, which holds the released weights of Command R7B (the repository was created on 2024-12-11 and its record gives its licence and its parameter count; the card's own text does not name a DOI). The card states what the model is and what it was trained for; the numbers of the architecture of the released weights are read from public copies of the configuration file of the checkpoint, which the repository holds behind its gate, and from the Hugging Face API, which the repository's own record makes public. The card links the technical report of the Command A model, arXiv 2504.00698, as the paper that describes how the model was developed.

## What it shows

- Command R7B is an open-weights research release of a 7-billion-parameter model with advanced capabilities optimised for reasoning, summarisation, question answering and code, trained for sophisticated tasks including retrieval-augmented generation (RAG) and tool use, with powerful agentic capabilities to use and combine multiple tools over multiple steps (Model Summary).
- It was developed by Cohere and Cohere Labs, is licensed CC-BY-NC with the requirement to adhere to Cohere Lab's Acceptable Use Policy, takes text as input and generates text as output, has a model size of 7 billion parameters and a context length of 128K (Model Summary; Model Details; Terms of Use).
- It is an auto-regressive language model that uses an optimised transformer architecture; after pre-training it uses supervised fine-tuning (SFT) and preference training to align its behaviour to human preferences for helpfulness and safety (Model Details).
- Its attention alternates three sliding-window layers of window size 4096 with RoPE and a fourth full-attention layer without positional embeddings, so that the full-attention layers allow unrestricted token interactions across the whole sequence (Model Details).
- It has been trained on 23 languages: English, French, Spanish, Italian, German, Portuguese, Japanese, Korean, Arabic, Chinese, Russian, Polish, Turkish, Vietnamese, Dutch, Czech, Indonesian, Ukrainian, Romanian, Greek, Hindi, Hebrew and Persian (Model Details).
- It was trained specifically for the final step of RAG, for conversational tool use with external tools such as APIs, databases and search engines, and for conversational and instruct modes; it can be configured as either, without a system preamble by default (RAG Capabilities; Tool Use Capabilities; Chat Capabilities).
- It has meaningfully improved code capabilities and is evaluated on enterprise-relevant code scenarios including SQL and code translation, where it outperforms other models of similar size (Code Capabilities).

## Limits

- The card states no number of layers, width, feed-forward width, attention heads, key-value heads, vocabulary or training tokens, and no optimizer, schedule, batch size or training precision; the architecture numbers come from the configuration of the released weights.
- The repository is gated: its `config.json` and its weights need an accepted licence agreement, and the card's own text names the attention mechanisms and the window size but no number of layers, width, feed-forward width, attention heads, key-value heads or vocabulary, and no normalization, activation or residual connection; the architecture numbers come from the configuration of the released weights.
- The card names the technical report of Command A (arXiv 2504.00698) as the paper that describes how the model was developed, but the report itself gives no architecture section of its own for Command R7B; it says only that R7B shares capability and architectural similarities to Command A.
- Its licence is CC-BY-NC and requires adherence to Cohere Lab's Acceptable Use Policy; it is not an open licence for commercial use.