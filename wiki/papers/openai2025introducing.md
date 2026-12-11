---
type: paper
title: "Introducing OpenAI o3 and o4-mini"
authors: [OpenAI]
year: 2025
venue: "OpenAI"
url: https://openai.com/index/introducing-o3-and-o4-mini/
aliases: ["Introducing o3 and o4-mini"]
summary: OpenAI's announcement of the release of OpenAI o3 and o4-mini on 16 April 2025, with their tool use, their image reasoning, their benchmark results and how they were made available.
review: draft
---

## What it shows

- Announces the release of OpenAI o3 and o4-mini on 16 April 2025, as the latest in OpenAI's o-series of models trained to think for longer before responding, and says that ChatGPT Plus, Pro and Team users would see o3, o4-mini and o4-mini-high in the model selector starting that day and that both models were available to developers through the Chat Completions and Responses APIs (Introduction; Access).
- Says that for the first time OpenAI's reasoning models can agentically use and combine every tool within ChatGPT, including searching the web, analyzing uploaded files and other data with Python, reasoning about visual inputs and generating images, and that both models were trained to use tools through reinforcement learning (Introduction; Continuing to scale reinforcement learning).
- Says that the models can integrate images directly into their chain of thought, so that a user can upload a photo of a whiteboard, a textbook diagram or a hand-drawn sketch, and that with tool use the models can rotate, zoom or transform images as part of their reasoning (Thinking with images).
- Describes o3 as OpenAI's most powerful reasoning model at the time, which sets a new state of the art on Codeforces, SWE-bench without a model-specific scaffold, and MMMU, and performs especially strongly on visual tasks such as analyzing images, charts and graphics (What's changed).
- Says that large-scale reinforcement learning during the development of o3 showed the same "more compute = better performance" trend as GPT-series pretraining, with an additional order of magnitude in both training compute and inference-time reasoning (Continuing to scale reinforcement learning).
- Reports that both models remain below the "High" threshold of OpenAI's Preparedness Framework in biological and chemical, cybersecurity and AI self-improvement capability, and that the safety training data was rebuilt with new refusal prompts (Safety).

## Limits

- It is a product announcement and not a technical report: it states no parameter count, no architecture, no model context length and no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format; the only context length it gives is the 256k used for the SWE-bench evaluation.
- The benchmark numbers are OpenAI's own runs, made at high reasoning-effort settings, and the footnotes record that some were run with tools or browsing, that browsing can find answers online, and that runs with browsing may not be reproducible in the API.
- The page has been updated after publication, and a note at its head says that the availability information reflects the April 2025 launch, that o3 and o4-mini are no longer available in ChatGPT and are deprecated in the API, and points to the current API models for the current experience.
- It records that a variant, o3-pro, was made available to Pro users and in the API on 10 June 2025 as a version of o3 designed to think longer; it gives no separate account of it.
