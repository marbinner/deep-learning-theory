---
type: paper
title: "Introducing ChatGPT"
authors: ["OpenAI"]
year: 2022
venue: "OpenAI blog"
url: https://openai.com/index/chatgpt/
aliases: ["Introducing ChatGPT"]
summary: OpenAI's announcement of ChatGPT on 30 November 2022, describing it as a sibling of InstructGPT fine-tuned from a model in the GPT-3.5 series with reinforcement learning from human feedback.
review: draft
---

## What it shows

- Introduces ChatGPT as a model that interacts in a conversational way and is a sibling of InstructGPT (Introduction).
- Says that ChatGPT was trained with reinforcement learning from human feedback, using the same methods as InstructGPT with slight differences in the data collection, beginning with supervised fine-tuning on conversations written by human trainers (Methods).
- Says that a reward model was fitted to rankings of model responses and that the model was fine-tuned with proximal policy optimization, over several iterations (Methods).
- Says that ChatGPT is fine-tuned from a model in the GPT-3.5 series, which finished training in early 2022 (Methods).

## Limits

- It is a product announcement and not a technical report: it gives no parameter count, architecture, context window, training-token count or pretraining data.
- It describes ChatGPT, not GPT-3.5 Turbo directly; the later announcement identifies `gpt-3.5-turbo` with the ChatGPT model.
- It gives no release date on the page as read beyond the page's own date, 30 November 2022.
