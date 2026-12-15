---
type: paper
title: "Releasing Claude Instant 1.2"
authors: [Anthropic]
year: 2023
venue: "Anthropic"
url: "https://www.anthropic.com/news/releasing-claude-instant-1-2"
aliases: ["Claude Instant 1.2 announcement"]
summary: "Anthropic's announcement of 9 August 2023 that Claude Instant 1.2, the latest version of its faster and lower-priced Claude Instant model, is available through the API, with its benchmark results against Claude Instant 1.1."
review: draft
---

The announcement is published on Anthropic's site on 9 August 2023 and is not on arXiv. The tool takes a page of one of its research sites for an article only when the page carries at least 300 words of text; this announcement carries fewer than that, so `dlt source` does not read it. `~/papers/releasing-claude-instant-1-2.txt` holds the text of the page as its article, copied from the page by hand, one paragraph per line after the three lines of the title, the developer and the date, and the address; the passages quoted in the wiki were copied from that text, and each entry of the evidence of this change names the lines of that file it rests on.

## What it shows

- Announces that businesses working with Claude can access the latest version of Claude Instant, version 1.2, through Anthropic's API, on the date of the post, 9 August 2023 (line 4).
- Says Claude Instant is Anthropic's faster, lower-priced yet still very capable model, which can handle a range of tasks including casual dialogue, text analysis, summarization, and document comprehension (line 4).
- Says Claude Instant 1.2 incorporates the strengths of Claude 2 in real-world use cases and shows significant gains in key areas like math, coding, reasoning, and safety, and that it generates longer, more structured responses and follows formatting instructions better, with improvements in quote extraction, multilingual capabilities, and question answering (line 5).
- Reports that Claude Instant 1.2 outperforms Claude Instant 1.1 on math and coding, achieving 58.7% on the Codex evaluation compared to 52.8% in Anthropic's previous model, and scoring 86.7% on the GSM8K benchmark compared to 80.9% for Claude Instant 1.1 (line 6).
- Says the model has improved on safety, hallucinating less and being more resistant to jailbreaks, as shown in Anthropic's automated red-teaming evaluation (line 8).
- Plots the performance of Claude Instant 1.1 compared to 1.2 and a safety evaluation of the Claude models, lower better (lines 7 and 9, the captions of the two figures of the page).

## Limits

The announcement is a product page, not a technical report or a model card: it states no parameter count, no architecture, no layer, width or head counts, no vocabulary size, no context length, no number of pretraining tokens, no optimizer, schedule, batch size or precision, and no description of the pretraining or post-training data or procedure. It publishes no configuration file, no weights and no licence. It does not say whether the model takes an image or another input besides text, and it names no modality. It says the model incorporates the strengths of Claude 2 but does not say how, so it names no distillation or post-training procedure.