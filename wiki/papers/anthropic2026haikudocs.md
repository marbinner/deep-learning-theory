---
type: paper
title: "Claude Haiku 5.5 - Claude Platform Docs"
authors: [Anthropic]
year: 2026
venue: "Anthropic documentation"
url: https://platform.claude.com/docs/en/models/haiku-5-5/overview
aliases: ["Claude Haiku 5.5 model page"]
summary: "Anthropic's documentation page for Claude Haiku 5.5, giving its context window, output limit, modalities, release date, knowledge and training-data cutoffs, effort setting and model identifiers."
review: draft
---

This is the model page in Anthropic's documentation, not a paper. It is served from `platform.claude.com`. The page's own heading and metadata title are "Claude Haiku 5.5"; this note uses the page's full HTML title, which adds the name of the site, because a paper note's title may not repeat the name of another note and the entry for the model has that name.

## What it shows

- Gives the release date as 7 October 2026, the context window as 1M tokens and the maximum output as 128K tokens, 300K on the Message Batches API with the `output-300k-2026-03-24` beta header (Capabilities and Availability tables).
- Gives the input and output as text and images in and text out, the thinking mode as adaptive with a default effort of `medium`, and the reliable knowledge cutoff and the training-data cutoff as June 2026 (Capabilities table).
- Says the model is built for high-volume, latency-sensitive work such as classification, routing, extraction and subagent tasks, and uses the same newer tokenizer as Claude 4.7 and later models, so the same text counts as approximately 30 percent more tokens than on Claude Haiku 4.5 (Overview).
- Lists the model identifiers on the Claude API, Amazon Bedrock (including its bedrock-runtime endpoint), Claude Models on Google Cloud, Microsoft Foundry and Claude Platform on AWS (Model IDs table).

## Limits

The page is a specification and a pointer to other documents: it states no parameter count, architecture, number of training tokens, optimizer or training procedure, and publishes no configuration file or weights. The page carries no publication date of its own; the year in this note is that of the model's release, whose page it is.
