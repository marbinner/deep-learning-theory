---
type: paper
title: "System Card: Claude Opus 4 & Claude Sonnet 4"
aliases: [Claude 4 system card]
authors: [Anthropic]
year: 2025
venue: Anthropic
url: "https://assets.claude.com/6d8a8055020700718b0c49369f60816ba2a7c285.pdf"
summary: Anthropic's system card for Claude Opus 4 and Claude Sonnet 4, which describes their training data, their extended thinking mode and the safety evaluations made before their release.
review: draft
---

## What it shows

- Introduces [[Claude Opus 4]] and [[Claude Sonnet 4]] as two hybrid reasoning large language models from Anthropic, with a default standard thinking mode and an extended thinking mode that users toggle between (Section 1, page 7; Section 1.1.2, page 8).
- Describes the training data and process: a proprietary mix of publicly available internet information as of March 2025, non-public data from third parties, data from data-labeling services and paid contractors, data from users who opted in, and data generated internally, with a variety of techniques including human feedback, Constitutional AI and the training of selected character traits used to elicit helpful, honest and harmless responses (Section 1.1.1, page 7).
- Records the release decision: Claude Opus 4 was deployed under the AI Safety Level 3 Standard and Claude Sonnet 4 under the AI Safety Level 2 Standard (Section 1.2.3, page 10).
- Reports the pre-deployment evaluations of safety, alignment, model welfare and reward hacking that the card describes (Sections 2 to 7).

## Limits

The card is a safety report and does not disclose the architecture of either model: it states no parameter count, depth, width, attention or feed-forward configuration, context length, pretraining token count, optimizer or licence. It publishes no configuration file and no weights.
