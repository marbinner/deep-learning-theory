---
type: paper
title: "Claude Haiku 4.5 - Claude Platform Docs"
authors: [Anthropic]
year: 2025
venue: "Anthropic documentation"
url: https://platform.claude.com/docs/en/models/haiku-4-5/overview
aliases: ["Claude Haiku 4.5 model page"]
summary: Anthropic's documentation page for Claude Haiku 4.5, giving its context window, output limit, modalities, release date, training-data cutoff and model identifiers.
review: draft
---

This is the model page in Anthropic's documentation, not a paper. It is served from `platform.claude.com`; the older address `docs.claude.com/en/docs/about-claude/models/overview` now serves the models overview, which lists Claude Haiku 4.5 and links to this page. The page's own heading and metadata title are "Claude Haiku 4.5"; this note uses the page's full HTML title, which adds the name of the site, because a paper note's title may not repeat the name of another note and the entry for the model has that name.

## What it shows

- Gives the release date as 15 October 2025 and the context window as 200K tokens, with a maximum output of 64K tokens and list prices of $1 and $5 per million input and output tokens (the page's Capabilities, Availability and Pricing tables).
- Gives the input and output as text and images in and text out, the thinking mode as extended, the reliable knowledge cutoff as February 2025 and the training-data cutoff as July 2025 (Capabilities table).
- Says that the model uses manual extended thinking with a thinking budget rather than adaptive thinking, and that the API alias `claude-haiku-4-5` resolves to the pinned snapshot `claude-haiku-4-5-20251001` (Good to know).

## Limits

The page is a specification and a pointer to other documents: it states no parameter count, architecture, number of training tokens, optimizer or training procedure, and publishes no configuration file or weights. The prices are list prices at the time the page was read. The page carries no publication date of its own; the year in this note is that of the model's release, whose page it is.
