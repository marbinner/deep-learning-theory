---
type: paper
title: "Claude 3 Haiku: our fastest model yet"
authors: [Anthropic]
year: 2024
venue: "Anthropic"
url: "https://www.anthropic.com/news/claude-3-haiku"
aliases: ["Claude 3 Haiku announcement"]
summary: "Anthropic's announcement of 13 March 2024 releasing Claude 3 Haiku, the fastest and most affordable model in its intelligence class: its speed, pricing, vision capability and availability."
review: draft
---

The announcement is published on Anthropic's site on 13 March 2024 and is not on arXiv; the page is readable by the tool, so the passages quoted in the wiki were copied from it.

## What it shows

- Announces the release of Claude 3 Haiku on 13 March 2024, as the fastest and most affordable model in its intelligence class, with state-of-the-art vision capabilities and strong performance on industry benchmarks, available in the Claude API and on claude.ai for Claude Pro subscribers.
- Reports that the model is three times faster than its peers for the vast majority of workloads, processing 21K tokens per second for prompts under 32K tokens, and says prompts over 32K tokens may experience 30-60% slower ingestion speeds.
- Says its pricing model has a 1:5 input-to-output token ratio, designed for enterprise workloads with longer prompts, and that for one US dollar it can process and analyze 400 Supreme Court cases (estimated at 10K tokens each) or 2,500 images (estimated at 1.6K tokens each).
- Says the model is available through the API, claude.ai and Amazon Bedrock, and will come to Google Cloud Vertex AI.

## Limits

The announcement is a product page, not a technical report: it states no parameter count, no architecture, no layer or head counts, no vocabulary size, no context window, no pretraining data or tokens, and no optimizer or schedule. The speed and cost figures are Anthropic's own.
