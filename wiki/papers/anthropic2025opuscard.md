---
type: paper
title: "System Card: Claude Opus 4.5"
authors: [Anthropic]
year: 2025
venue: Anthropic
url: https://assets.claude.com/bf10f64990cfda0ba858290be7b8cc6317685f47.pdf
aliases: ["Claude Opus 4.5 system card"]
summary: Anthropic's system card for Claude Opus 4.5, which describes the model's training data, post-training and extended thinking mode and reports its safeguards, agentic, alignment, welfare and Responsible Scaling Policy evaluations.
review: draft
---

The system card is published by Anthropic on its own site and is not on arXiv. Its landing page is https://www.anthropic.com/claude-opus-4-5-system-card; the `url` above is the address of the PDF itself, which that page redirects to. The tool does not read a PDF, so the passages quoted in the wiki were copied from the PDF itself.

## What it shows

- Introduces Claude Opus 4.5 as a new large language model developed by Anthropic, and describes it as a hybrid reasoning model, similar in setup to every Claude model since (and including) Claude Sonnet 3.7: users toggle between a default mode that answers at once and an “extended thinking” mode in which the model deliberates longer before responding (Section 1, Section 1.1.2).
- Says that a new “effort” parameter gives users control over how extensively the model reasons about a prompt, over all tokens including thinking tokens, function calls, function results and user-facing blocks (Section 1.1.2).
- Says that the model was trained on a proprietary mix of publicly available information from the internet up to May 2025, non-public data from third parties, data provided by data-labeling services and paid contractors, data from Claude users who have opted in to have their data used for training, and data generated internally at Anthropic, and that after the pretraining process it underwent substantial post-training and fine-tuning involving a variety of techniques including reinforcement learning from human feedback and reinforcement learning from AI feedback (Section 1.1.1).
- Reports that Anthropic deployed Claude Opus 4.5 under the AI Safety Level 3 Standard, informed by the testing described in the card (Abstract), and that after its AI Safety Level determination process Anthropic decided to release the model under the ASL-3 Standard (Section 1.2.3).
- Reports capability evaluations, with the results of Table 2.3.A run with a 64k thinking budget, interleaved scratchpads, a 200k context window, default effort (high) and default sampling settings, except where a footnote says otherwise (Section 2.3); the FinanceAgent evaluation runs with a 1M context setting (Section 2.13), and the memory tool and new context tool were configured with a 200k token context and up to 1M total tokens across resets (Section 2.6).
- Reports safeguards and harmlessness, agentic safety, alignment and model welfare, reward hacking, and the chemical, biological, radiological and nuclear, autonomy and cyber evaluations of the Responsible Scaling Policy (Sections 3-7).

## Limits

The card is a safety and deployment document, not a technical report: it states no parameter count, no layer, width, head or vocabulary count, no number of pretraining tokens, and no optimizer, schedule, batch size or number format of pretraining. It publishes no weights, names no licence and gives no configuration file. It names no fixed context length for the model: the 200k-token window of Table 2.3.A is the setting of those results, and the 1M of Section 2.13 and Section 2.6 are evaluation and configuration settings, not stated maxima. The card is dated November 2025 and its Changelog records a revision of November 24, 2025.