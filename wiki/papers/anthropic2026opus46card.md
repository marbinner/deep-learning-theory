---
type: paper
title: "System Card: Claude Opus 4.6"
authors: [Anthropic]
year: 2026
venue: "Anthropic"
url: https://assets.claude.com/6a5fa276ac68b9aeb0c8b6af5fa36326e0e166dd.pdf
aliases: ["Claude Opus 4.6 system card"]
summary: "Anthropic's system card for Claude Opus 4.6, dated February 2026: its training data, post-training and adaptive thinking mode, and its capability, safeguards, alignment, welfare and Responsible Scaling Policy evaluations."
review: draft
---

The system card is published by Anthropic on its own site and is not on arXiv. Its landing page is https://www.anthropic.com/claude-opus-4-6-system-card; the `url` above is the address of the PDF itself, which that page redirects to. The tool does not read a PDF, so the passages quoted in the wiki were copied from the PDF by hand; the card's text was extracted with a PDF reader and compared word for word.

## What it shows

- Introduces Claude Opus 4.6 as a new large language model developed by Anthropic, and reports that its capabilities evaluations showed it to be in almost all cases an upgrade, sometimes substantially, on Claude Opus 4.5, with significant improvements in long-context reasoning, knowledge work, research and analysis (Section 1).
- Describes the model as a frontier model with strong capabilities in software engineering, agentic tasks, long context reasoning and knowledge work, including financial analysis, document creation and multi-step research workflows (Abstract).
- Says that the model was trained on a proprietary mix of publicly available information from the internet up to May 2025, non-public data from third parties, data provided by data-labeling services and paid contractors, data from Claude users who have opted in to have their data used for training, and data generated internally at Anthropic, cleaned and filtered with methods including deduplication and classification, and collected by a general-purpose web crawler that follows robots.txt instructions (Section 1.1.1).
- Says that after the pretraining process the model underwent substantial post-training and fine-tuning, with the intention of making it a helpful, honest, and harmless assistant, involving a variety of techniques including reinforcement learning from human feedback (RLHF) and reinforcement learning from AI feedback (Section 1.1.1).
- Describes the extended thinking mode, which the model retains, and a new adaptive thinking mode, available for API customers, in which the model calibrates its own depth of reasoning to the task; this interacts with the model's effort parameter, which now has four settings, low, medium, high and max, with high the default (Section 1.1.2).
- Reports that, informed by the testing described in the card, Anthropic deployed Claude Opus 4.6 under the AI Safety Level 3 Standard (Abstract, Section 1), and that after its AI Safety Level determination process it decided to release the model under the ASL-3 Standard (Section 1.2.3); the card's determination is that the model does not cross either the AI R&D-4 or the CBRN-4 capability threshold (Section 1.2.4).
- Reports capability evaluations, with the results of Table 2.3.A run with adaptive thinking, max effort and default sampling settings, averaged over five trials, and context window sizes that are evaluation-dependent and never exceed 1M (Section 2.3); the multimodal evaluations read scientific figures, college-level questions and charts as images (Section 2.19).
- Reports safeguards and harmlessness, user wellbeing, bias, honesty, agentic safety, alignment and model welfare assessments, and the Responsible Scaling Policy evaluations of chemical, biological, radiological and nuclear, autonomy and cyber capabilities (Sections 3-8).

## Limits

The card is a safety and deployment document, not a technical report: it states no parameter count, no layer, width, head or vocabulary count, no number of pretraining tokens, and no optimizer, schedule, batch size or number format of pretraining. It publishes no weights, names no licence and gives no configuration file. It names no fixed context length for the model: the context window sizes of its evaluations are evaluation-dependent and never exceed 1M (Table 2.3.A), which are evaluation settings rather than a stated maximum. The card is dated February 2026; its Changelog records revisions of February 6, February 10 and February 17 and March 6, 2026.