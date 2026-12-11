---
type: paper
title: "Model Card and Evaluations for Claude Models"
authors: [Anthropic]
year: 2023
venue: "Anthropic"
url: https://assets.claude.com/bd2a28d2535bfb0494cc8e2a3bf135d2e7523226.pdf
aliases: [Claude 2 Model Card]
summary: "Anthropic's model card for Claude 2: a transformer trained by unsupervised learning, RLHF and Constitutional AI, with its training data, its 200K-token trained context window, and its evaluations."
review: draft
---

The model card is published by Anthropic on its own site and is not on arXiv. It is the PDF that the announcement of Claude 2 links; the `url` above is the address of the PDF itself. The tool does not read a PDF, so the passages quoted in the wiki were copied from the PDF by hand.

## What it shows

- Says that Claude 2 is Anthropic's most capable system yet, developed by Anthropic and released in July 2023, and that it represents a continuous evolution from earlier Claude models rather than a transformative change (Sections 1 and 2).
- Says that both Claude 2 and previous Claude models are general-purpose large language models that use a transformer architecture and are trained via unsupervised learning, RLHF, and Constitutional AI, including both a supervised and a reinforcement learning phase (Section 2, "Model details").
- Says that Claude models are trained on a proprietary mix of publicly available information from the internet, datasets licensed from third-party businesses, and data that users affirmatively share or that crowd workers provide; that Claude 2's training data cuts off in early 2023, with roughly 10 percent of the data non-English (Section 2, "Training Data").
- Says that Claude 2 was trained to have a context window of 200K tokens, roughly 150,000 words, while 100K tokens are supported at launch (Section 4.2).
- Reports benchmark results against Claude 1.3 and Claude Instant 1.1: Codex HumanEval 71.2%, GSM8k 88.0%, MMLU 78.5%, TriviaQA 87.5%, QuALITY 83.2%, ARC-Challenge 91.0%, RACE-H 88.3%, MBE 76.5%, and USMLE Steps 1 to 3 at 68.9%, 63.3% and 67.2% (Section 4.3).
- Reports that on a held-out set of 328 red-teaming prompts Claude 2 gave a response judged more harmful than the reference refusal in four cases according to automated evaluation, and that on the BBQ bias benchmark Claude 2 is a bit less biased than Claude 1 models, a result the card presents as one metric with room for further improvement (Sections 2 and 3.2, 3.4).
- Says that Claude models still confabulate, do not search the web, and answer only from data before early 2023, and that they perform less strongly on low-resource languages (Section 2, "Unintended uses and limitations").

## Limits

The card is a safety and evaluation report, not a technical report: it states no parameter count, no layer or head counts, no vocabulary size, no number of pretraining tokens, no optimizer, no learning-rate schedule, no batch size and no precision. It gives no configuration file and says nothing about weights or a licence. The capability and safety figures are Anthropic's own evaluations.