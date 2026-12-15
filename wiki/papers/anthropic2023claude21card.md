---
type: paper
title: "Claude 2.1 Model Card Appendix"
authors: [Anthropic]
year: 2023
venue: "Anthropic"
url: "https://assets.claude.com/5c49cc247484cecf107c699baf29250302e5da70.pdf"
aliases: [Claude 2.1 model card]
summary: "Anthropic's appendix to the Claude 2 model card, added 21 November 2023: Claude 2.1 builds product features on top of Claude 2.0 rather than being a new base model, offers the full 200K context window, and improves on honesty metrics."
review: draft
---

The appendix is published by Anthropic as a PDF linked from the announcement of Claude 2.1 and is not on arXiv; the tool does not read a PDF, so the passages quoted in the wiki were copied from the PDF by hand. The PDF is the Claude 2 model card of July 2023 with an appendix of two pages added on 21 November 2023, the day of the announcement, according to the date embedded in the file; its original file name, which the announcement's page data records, is `ModelCardClaudev2_with_appendix_v1.pdf`. The appendix says that, since Claude 2.1 is not a new base model, Anthropic provides an appendix rather than a completely new model card, and that in most other respects Claude 2.1 remains similar to Claude 2.0.

## What it shows

- Says Claude 2.1 is a new release which builds additional product features and functionality on top of Claude 2.0, and that since it is not a new base model the appendix is provided rather than a completely new model card (Appendix, Section 1).
- Says that, as mentioned in the main model card, Claude 2.0 has been trained to have a context window of 200K tokens, corresponding to roughly 150,000 words, that the initial product launch of Claude 2.0 supported only 100K, and that support has now been increased to the full 200K context window (Appendix, Section 2).
- Reports that long context windows can be unreliable in the initial implementation, with models sometimes missing information mid-way through a body of text, and that the 2.1 update includes improvements to Claude's ability to properly use this full context without making mistakes; its evaluations test Claude's accuracy at recalling information from all sections of a long body of text or document (Appendix, Section 2, Figure 1).
- Reports improvements on a number of honesty metrics: on factual accuracy, tested on a curated large set of complex, factual questions probing known weaknesses, Claude 2.1 was significantly more likely to demur rather than provide incorrect information; and on faithfulness to long documents, Claude 2.1 demonstrated a 30% reduction in incorrect answers and a 3-4x lower rate of mistakenly concluding a document supports a particular claim, with the internal evaluations for that metric still in early stages (Appendix, Section 3).

## Limits

The appendix is a safety and product-update report, not a technical report: it states no parameter count, no architecture, no layer or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no precision. It gives no configuration file and says nothing about weights, a licence, or the training data of Claude 2.1 beyond what the main card says of Claude 2. Its honesty figures are Anthropic's own evaluations, and the faithfulness-to-long-documents evaluations it describes as still in early stages of development.
