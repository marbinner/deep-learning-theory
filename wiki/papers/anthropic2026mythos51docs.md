---
type: paper
title: "Claude Mythos 5.1 - Claude Platform Docs"
authors: [Anthropic]
year: 2026
venue: "Anthropic documentation"
url: https://platform.claude.com/docs/en/models/mythos-5-1/overview
aliases: ["Claude Mythos 5.1 model page"]
summary: "Anthropic's documentation page for Claude Mythos 5.1, giving its context window, output limit, modalities, thinking mode, knowledge cutoff, pricing and model identifiers."
review: draft
---

This is the model page in Anthropic's documentation, not a paper. It is served from `platform.claude.com`. The page's own heading and metadata title are "Claude Mythos 5.1"; this note uses the page's full HTML title, which adds the name of the site, because a paper note's title may not repeat the name of another note and the entry for the model has that name.

## What it shows

- Says that Claude Mythos 5.1 is available only to organizations verified through Anthropic's verification programs, such as the Cyber Verification Program, and that it has the same specifications and pricing as Claude Fable 5.1 (Overview).
- Gives the release date as 1 September 2026, the context window as 1M tokens and the maximum output as 128K tokens (Availability and Capabilities tables).
- Gives the input and output as text and images in and text out, the thinking as adaptive and always on with a default effort of `high`, and the reliable knowledge cutoff and the training-data cutoff as June 2026 (Capabilities table).
- Gives the pricing as $10 per million input tokens and $50 per million output tokens, with batch requests at half price, cache reads at 2.5% of the base input price, and 5-minute and 1-hour cache writes at $12.50 and $20 per million tokens (Pricing table).
- Lists the model identifiers on the Claude API, Amazon Bedrock (including its bedrock-runtime endpoint), Claude Models on Google Cloud (Google managed and Anthropic managed) and Microsoft Foundry (Model IDs table).
- Gives the status as active with verification required and the retirement as not sooner than 1 September 2027 (Availability table).

## Limits

The page is a specification and a pointer to other documents: it states no parameter count, no architecture, no number of training tokens or training procedure, and publishes no configuration file or weights. The prices are list prices at the time the page was read. The page carries no publication date of its own; the year in this note is that of the model's release, whose page it is.