---
type: paper
title: "System Card: Claude Haiku 4.5"
authors: [Anthropic]
year: 2025
venue: Anthropic
url: https://assets.claude.com/7aad69bf12627d42234e01ee7c36305dc2f6a970.pdf
aliases: ["Claude Haiku 4.5 system card"]
summary: Anthropic's system card for Claude Haiku 4.5, which describes the model's training data and extended thinking mode and reports its safeguards, agentic, alignment, welfare and Responsible Scaling Policy evaluations.
review: draft
---

The system card is published by Anthropic on its own site and is not on arXiv. Its landing page is https://www.anthropic.com/claude-haiku-4-5-system-card; the `url` above is the address of the PDF itself, which that page redirects to. The tool does not read a PDF, so the passages quoted in the wiki were copied from the PDF itself.

## What it shows

- Introduces Claude Haiku 4.5 as a hybrid reasoning large language model from Anthropic in its small, fast model class, particularly effective at coding tasks and computer use, and records that it was deployed under the AI Safety Level 2 standard (Abstract).
- Says that the model was trained on a proprietary mix of publicly available information from the internet up to February 2025, non-public data from third parties, data provided by data-labeling services and paid contractors, data from Claude users who opted in to have their data used for training, and data generated internally at Anthropic, and that after pretraining it underwent substantial post-training and fine-tuning with a variety of techniques including reinforcement learning from human feedback and from AI feedback (Section 1.1.1).
- Describes the extended thinking mode, which a user toggles on and which the model answers in after more consideration, after which the user can read the model's chain of thought; when that is very long, a second instance of the model summarizes it beyond a certain point (Section 1.1.2).
- Gives the context window at release as 200K tokens and says that the model was trained to be explicitly context-aware, with information about how much of the window has been used (Section 1.1.3).
- Reports the ASL-3 rule-out evaluations and finds that the model stayed well below the ASL-3 thresholds in every domain of concern, with automated evaluations similar to Claude Sonnet 4, which was deployed with ASL-2 safeguards (Section 1.2).
- Reports evaluations of safeguards and harmlessness (Section 2), agentic safety including prompt injection (Section 3), alignment and model welfare (Section 4), reward hacking (Section 5), and the chemical, biological, radiological and nuclear, autonomy and cyber evaluations of the Responsible Scaling Policy (Section 6).

## Limits

The card is a safety and deployment document, not a technical report: it states no parameter count, no layer, width, head or vocabulary count, no number of pretraining tokens, and no optimizer, schedule, batch size or number format. It publishes no weights, names no licence and gives no configuration file. Its benchmark results are not in the card: it refers to the launch post for them (Section 1). Most evaluations are Anthropic's own: those of Section 2 were run on the final model or a near-final snapshot, and the card refers to the Claude Sonnet 4.5 system card for their methods, while Section 6 reports the results from the snapshot that scored highest in most evaluations, among several snapshots that include helpful-only versions of the model.
