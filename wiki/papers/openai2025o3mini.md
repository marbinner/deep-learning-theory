---
type: paper
title: "OpenAI o3-mini"
authors: [OpenAI]
year: 2025
venue: "OpenAI"
url: https://openai.com/index/openai-o3-mini/
aliases: ["Introducing OpenAI o3-mini", "OpenAI o3-mini announcement"]
summary: OpenAI's announcement of the release of OpenAI o3-mini on 31 January 2025, with its STEM benchmarks, its reasoning-effort settings, its developer features and how it was made available.
review: draft
---

## What it shows

- Announces the release of OpenAI o3-mini on 31 January 2025 as the newest, most cost-efficient model in OpenAI's reasoning series, available in ChatGPT and the API, and says it was previewed in December 2024 (opening section).
- Says o3-mini is optimized for STEM reasoning, with particular strength in science, mathematics and coding, and that it maintains the low cost and reduced latency of OpenAI o1-mini (opening section and "Fast, powerful, and optimized for STEM reasoning").
- Says o3-mini is OpenAI's first small reasoning model to support function calling, Structured Outputs and developer messages, and that it supports streaming like o1-mini and o1-preview (opening section).
- Says developers can choose between three reasoning-effort options — low, medium and high — and that o3-mini does not support vision capabilities (opening section).
- Says ChatGPT Plus, Team and Pro users could access o3-mini from that day and that it would replace OpenAI o1-mini in the model picker, with higher rate limits and lower latency, and that free-plan users could try it by selecting "Reason" (opening section).
- Reports scores on AIME 2024, GPQA Diamond, FrontierMath, Codeforces, SWE-bench Verified, LiveBench coding, general-knowledge evaluations and human-preference evaluations, and says that with medium reasoning effort o3-mini matches o1 on some of the most challenging reasoning and intelligence evaluations (benchmark sections).
- Says a key technique for teaching o3-mini to respond safely is deliberative alignment, that it surpasses GPT-4o on challenging safety and jailbreak evaluations, and that details are in the o3-mini system card (Safety).

## Limits

- The announcement is a product post and not a technical report: it states no parameter count, no architecture, no model context length and no number of pretraining tokens, and no optimizer, learning-rate schedule, batch size or number format.
- The benchmark numbers are OpenAI's own runs, at the reasoning-effort settings it names; the FrontierMath numbers are provisional, and the SWE-bench results use a fixed subset of n=477 verified tasks.
- The page has been updated after publication: it now says that the ChatGPT access information reflects the January 2025 launch and that o3-mini is deprecated in the API.
- It describes `o3-mini-high`, a higher-intelligence version offered in the model picker, and gives no separate account of it.