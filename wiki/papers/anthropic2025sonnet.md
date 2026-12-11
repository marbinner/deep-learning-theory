---
type: paper
title: "Claude 3.7 Sonnet and Claude Code"
authors: [Anthropic]
year: 2025
venue: "Anthropic"
url: "https://www.anthropic.com/news/claude-3-7-sonnet"
aliases: [Claude 3.7 Sonnet and Claude Code]
summary: Anthropic's announcement of Claude 3.7 Sonnet on 24 February 2025, presenting it as the first hybrid reasoning model on the market and introducing Claude Code alongside it.
review: draft
---

## What it shows

- Anthropic announced Claude 3.7 Sonnet on 24 February 2025 and calls it the first hybrid reasoning model on the market: it answers normally in standard mode or thinks step by step in extended thinking mode, and API users can set a thinking budget of up to its output limit of 128,000 tokens.
- The model is available on all Claude plans, the Claude Developer Platform, Amazon Bedrock and Google Cloud's Vertex AI, and extended thinking is available on every surface except the free tier.
- In both modes it is priced at $3 per million input tokens and $15 per million output tokens, including thinking tokens.
- The announcement reports state-of-the-art results on SWE-bench Verified and TAU-bench and describes the scaffolding used for each, and it introduces Claude Code as a limited research preview.

## Limits

- This is a developer announcement, not a technical report: it gives no parameter count, architecture, training data mix or training procedure.
- The benchmark results are Anthropic's own and are reported with hand-written scaffolding and, for the high-compute SWE-bench number, parallel sampling, test-based rejection and a scoring model.
- The claim that the model is the first hybrid reasoning model on the market is the developer's, and the page gives no comparison with models that were not released.