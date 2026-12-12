---
type: paper
title: "New models and developer products announced at DevDay"
authors: ["OpenAI"]
year: 2023
venue: "OpenAI"
url: "https://openai.com/index/new-models-and-developer-products-announced-at-devday/"
aliases: ["OpenAI 2023 DevDay announcement"]
summary: "OpenAI's announcement of 6 November 2023: the GPT-4 Turbo preview with a 128k context window and lower prices, the Assistants API, GPT-4 Turbo with vision, the DALL·E 3 and text-to-speech APIs, and more."
review: draft
---

The announcement is published on OpenAI's site on 6 November 2023 and is not on arXiv. It is the page that introduces GPT-4 Turbo, and the wiki quotes it where the model is described.

## What it shows

- Launches a preview of the next generation of GPT-4, named GPT-4 Turbo, as more capable than GPT-4 and with knowledge of world events up to April 2023 (section "GPT‑4 Turbo with 128K context").
- Says GPT-4 Turbo has a 128k context window, enough for the equivalent of more than 300 pages of text in a single prompt, and that its input tokens are 3x and its output tokens 2x cheaper than GPT-4's (section "GPT‑4 Turbo with 128K context"; section "Lower prices").
- Says GPT-4 Turbo is available to paying developers through the API under the name `gpt-4-1106-preview`, with the stable production-ready model planned for the coming weeks (section "GPT‑4 Turbo with 128K context").
- Announces that GPT-4 Turbo can accept images as inputs in the Chat Completions API, under the name `gpt-4-vision-preview`, with vision support planned for the main model as part of its stable release (section "GPT‑4 Turbo with vision").
- Announces the Assistants API with Code Interpreter, Retrieval and function calling, improved instruction following and JSON mode, reproducible outputs through a `seed` parameter, and the DALL·E 3 and text-to-speech APIs (sections "Assistants API, Retrieval, and Code Interpreter", "Improved instruction following and JSON mode", "Reproducible outputs and log probabilities", "DALL·E 3", "Text-to-speech (TTS)").

## Limits

It is a product announcement and not a technical report: it states no parameter count, no architecture, no layer, width or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, learning-rate schedule, batch size or number format, and no pretraining or post-training procedure. It publishes no weights and names no licence for them.
