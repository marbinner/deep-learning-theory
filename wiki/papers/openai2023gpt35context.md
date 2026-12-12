---
type: paper
title: "Function calling and other API updates"
authors: ["Atty Eleti", "Jeff Harris", "Logan Kilpatrick"]
year: 2023
venue: "OpenAI blog"
url: https://openai.com/index/function-calling-and-other-api-updates/
aliases: ["Function calling and other API updates"]
summary: OpenAI's announcement of 13 June 2023 of function calling, a 16k-context version of GPT-3.5 Turbo and lower prices, which also says that gpt-3.5-turbo powers ChatGPT.
review: draft
---

## What it shows

- Announces function calling in the Chat Completions API, updated `gpt-4` and `gpt-3.5-turbo` models, and a new 16k-context version of `gpt-3.5-turbo` beside the standard 4k version (Introduction).
- Says that `gpt-3.5-turbo` is OpenAI's most popular chat model and powers ChatGPT for millions of users (Lower pricing).
- Says that `gpt-3.5-turbo-16k` offers four times the context length of `gpt-3.5-turbo`, so that the standard version has a 4k context (GPT-3.5 Turbo).
- Says that `gpt-3.5-turbo-0613` includes function calling and more reliable steerability through the system message (GPT-3.5 Turbo).
- Says that the models come with the data privacy and security guarantees that OpenAI introduced on 1 March (Introduction).

## Limits

- It is a product announcement and not a technical report: it gives no parameter count, architecture, training data, training method or post-training method.
- It gives the context of the 16k version as 16k and the standard version as 4k, not the exact token counts of the final snapshots, which the model card gives.
- It is dated 13 June 2023 and describes the models of that date, not the final `gpt-3.5-turbo-0125`.
