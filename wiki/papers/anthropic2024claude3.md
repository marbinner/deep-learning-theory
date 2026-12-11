---
type: paper
title: "The Claude 3 Model Family: Opus, Sonnet, Haiku"
authors: [Anthropic]
year: 2024
venue: "Anthropic"
url: https://assets.claude.com/c6a80a657af445f40e31afac050f3bf76d3b1404.pdf
aliases: [Claude 3 Model Card]
summary: "Anthropic's model card for the Claude 3 family, describing Claude 3 Opus, Sonnet and Haiku: their training data and process, their vision capability, and the evaluations behind their release."
review: draft
---

The model card is published by Anthropic on its own site and is not on arXiv. Its landing page is https://www.anthropic.com/claude-3-model-card; the `url` above is the address of the PDF itself, which that page serves. The tool does not read a PDF, so the passages quoted in the wiki were copied from the PDF by hand.

## What it shows

- Describes Claude 3 as a family of large multimodal models: Claude 3 Opus, the most capable offering, Claude 3 Sonnet, and Claude 3 Haiku; all new models have vision capabilities that enable them to process and analyze image data (Abstract).
- Says that the family was developed by Anthropic and announced in March 2024, is available through the consumer offerings, the Anthropic API, Amazon Bedrock and Google Vertex AI, and has a knowledge cutoff of August 2023 (Section 1).
- Reports that Claude 3 models were trained on a proprietary mix of publicly available information on the internet as of August 2023, non-public third-party data, data from data-labeling services and paid contractors, and internally generated data, with deduplication and classification for cleaning and filtering, and that no user prompt or output data was used for training (Section 2.5).
- Says that Claude was trained with a focus on being helpful, harmless and honest: pre-training on large diverse data through methods like word prediction, and human feedback techniques that elicit helpful, harmless, honest responses, with rules and principles such as those of the UN Declaration of Human Rights, and with an additional constitution principle added for the Claude 3 models to encourage respect for disability (Section 2.6).
- Reports that the models support contexts reaching at least 1M tokens while 200k-token contexts are offered in production (Section 5.8), and that Claude 3 Opus achieves a 99.4% average recall on the Needle in a Haystack evaluation, 98.3% at 200k context length (Section 5.8.2).
- Reports that the catastrophic-risk evaluations showed no indicators of catastrophic risk and that all Claude 3 models are classified as ASL-2 (Section 6).

## Limits

The card is a safety and evaluation report, not a technical report: it states no parameter count, no architecture, no layer or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no precision. It gives no configuration file. The capability and safety figures are Anthropic's own evaluations.
