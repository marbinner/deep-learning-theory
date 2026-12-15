---
type: paper
title: "Introducing Claude Haiku 5.5"
authors: [Anthropic]
year: 2026
venue: "Anthropic"
url: "https://www.anthropic.com/claude-haiku-5-5"
aliases: ["Claude Haiku 5.5 announcement"]
summary: "Anthropic's announcement of 7 October 2026 releasing Claude Haiku 5.5, its cheapest, fastest and most capable small model: its benchmarks, adjustable effort setting, pricing and availability."
review: draft
---

The announcement is published on Anthropic's site on 7 October 2026 and is not on arXiv; the page is readable by the tool, so the passages quoted in the wiki were copied from it.

## What it shows

- Introduces Claude Haiku 5.5 as the cheapest, fastest and most capable small model Anthropic has released, designed for high-volume, cost-sensitive tasks such as summaries, compactions, database queries and classification requests, and suited as a subagent for coding work and for speed-sensitive tasks like live customer support and browser use (opening section).
- Says that on average the model now costs around 75% less to run than Claude Haiku 4.5, and that it is priced 90% lower for requests up to 100,000 tokens and 50% lower for requests over 100,000 tokens (section "Performance" and footnote 2).
- Reports benchmark results against Claude Haiku 4.5 and GPT-6 Luna, with Claude Sonnet 5.5 shown for reference, including 72.4% on OSWorld 2.1 (offline subset), 45.9% on Humanity's Last Exam without tools and 57.4% with tools, and 39.2% on Terminal-Bench 4.0 (section "Performance").
- Says that Haiku 5.5 is the first Haiku-class model to come with an adjustable effort setting, so that users can decide whether to optimize for cost or intelligence (section "Performance").
- Reports that the model has an updated tokenizer, similar to Claude Sonnet 5.5's and Claude Opus 5.5's, which means it uses slightly more tokens per task (footnote 2).
- Reports that its alignment and safeguards improved over Haiku 4.5, with cybersecurity safeguards more restrictive than Haiku 4.5's but somewhat less restrictive than those applied to other recent models, and biology safeguards the same as for Sonnet 5, Sonnet 5.5 and Opus 5 (section "Safety").
- Says the model is available on all platforms, including Amazon Web Services, Google Cloud and Microsoft Azure, on the Claude Platform under the identifier `claude-haiku-5-5` (section "Availability").

## Limits

The announcement is a product page, not a technical report: it states no parameter count, no architecture, no layer, head or vocabulary count, no context window, no pretraining data or tokens, and no optimizer or schedule. The benchmark and cost figures are Anthropic's own.
