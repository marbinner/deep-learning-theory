---
type: paper
title: "Command R+ model card"
aliases: ["c4ai-command-r-plus model card", "Command R+ model card (April 2024)"]
authors: [Cohere, "Cohere Labs"]
year: 2024
venue: "Hugging Face model card"
url: https://huggingface.co/CohereLabs/c4ai-command-r-plus
summary: The model card of Command R+, Cohere's open-weights 104-billion-parameter language model of April 2024, with its licence, context length, languages and alignment by fine-tuning and preference training.
review: draft
---

The model card is the README of the Hugging Face repository `CohereLabs/c4ai-command-r-plus`, which holds the released weights of Command R+ (the repository was created on 2024-04-03 and its record gives its licence, its parameter count and its DOI `10.57967/hf/3138`). The card states what the model is and what it was trained for; the numbers of the architecture of the released weights are read from the configuration file of the checkpoint, which the repository holds behind its gate, and from the Hugging Face API, which the repository's own record makes public.

## What it shows

- Command R+ is an open-weights research release of a 104-billion-parameter model with advanced retrieval-augmented generation (RAG) and tool-use capabilities, including multi-step tool use (Model Summary).
- It was developed by Cohere and Cohere Labs, is licensed CC-BY-NC with an acceptable use addendum, has a context length of 128K and a model size of 104 billion parameters (Model Summary).
- It is a multilingual model evaluated in 10 languages: English, French, Spanish, Italian, German, Brazilian Portuguese, Japanese, Korean, Arabic and Simplified Chinese; the pre-training data additionally included 13 languages: Russian, Polish, Turkish, Vietnamese, Dutch, Czech, Indonesian, Ukrainian, Romanian, Greek, Hindi, Hebrew and Persian (Model Summary; Model Details).
- It takes text as input and generates text as output; it is an auto-regressive language model that uses an optimized transformer architecture, and after pre-training it uses supervised fine-tuning (SFT) and preference training to align its behaviour to human preferences for helpfulness and safety (Model Details).
- It was specifically trained with grounded generation capabilities (citations to supplied document snippets, for RAG), single-step tool use ("Function Calling") and multi-step tool use ("Agents"), each by a mixture of supervised fine-tuning and preference fine-tuning under a specific prompt template (Grounded Generation and RAG Capabilities; Single-Step Tool Use Capabilities; Multi-Step Tool Use Capabilities).
- It reports Open LLM leaderboard results: an average of 74.6 over Arc (Challenge), Hella Swag, MMLU, Truthful QA, Winogrande and GSM8k (Evaluations).
- The repository holds a newer version of the model, `c4ai-command-r-plus-08-2024`, and the card links it as such (repository notice).

## Limits

- The card states no number of layers, width, feed-forward width, attention heads, vocabulary, training tokens, optimizer, schedule, batch size or training precision; the architecture numbers come from the configuration of the released weights.
- The repository is gated: its `config.json` and its weights need an accepted licence agreement, and the card's own text does not name the attention mechanism, the positional encoding, the normalization, the activation or the residual connection of the model.
- The card gives no technical report for the model: the release has no paper on arXiv, and the card is the source of what it states.
- Its licence is CC-BY-NC with an acceptable use addendum and requires adherence to Cohere Labs' Acceptable Use Policy; it is not an open licence for commercial use.