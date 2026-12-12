---
type: paper
title: "Introducing APIs for GPT-3.5 Turbo and Whisper"
authors: ["Greg Brockman", "Atty Eleti", "Elie Georges", "Joanne Jang", "Logan Kilpatrick", "Rachel Lim", "Luke Miller", "Michelle Pokrass"]
year: 2023
venue: "OpenAI blog"
url: https://openai.com/index/introducing-chatgpt-and-whisper-apis/
aliases: ["Introducing APIs for GPT-3.5 Turbo and Whisper"]
summary: OpenAI's announcement that the GPT-3.5 Turbo and Whisper APIs were available, naming gpt-3.5-turbo as the same model used in the ChatGPT product.
review: draft
---

## What it shows

- Announces that the ChatGPT and Whisper models are available in OpenAI's API (Introduction).
- Says that the model released that day, `gpt-3.5-turbo`, is the same model used in the ChatGPT product, is priced at $0.002 per 1,000 tokens and is 10 times cheaper than OpenAI's existing GPT-3.5 models (GPT-3.5 API).
- Says that ChatGPT models consume a sequence of messages with metadata, rendered to the model as tokens in a format called Chat Markup Language (GPT-3.5 API).
- Says that `gpt-3.5-turbo` always points to OpenAI's recommended stable model and that `gpt-3.5-turbo-0301` was released that day and would be supported through at least 1 June (ChatGPT upgrades).

## Limits

- It is a product announcement and not a technical report: it gives no parameter count, architecture, context window, training data or training method.
- It does not print its original publication date on the page as read; the announcement of the API is the one that introduced the privacy and security guarantees that OpenAI later dates to 1 March (the June 2023 update says so).
- It describes the model at its first release; later snapshots changed the context window and the behaviour, and the model card describes the final one.
