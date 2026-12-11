---
type: paper
title: "Model Card Addendum: Claude 3.5 Haiku and Upgraded Claude 3.5 Sonnet"
authors: [Anthropic]
year: 2024
venue: "Anthropic"
url: "https://assets.anthropic.com/m/1cd9d098ac3e6467/original/Claude-3-Model-Card-October-Addendum.pdf"
aliases: ["Anthropic 2024 Haiku model card"]
summary: "The October 2024 addendum to Anthropic's Claude 3 model card, describing Claude 3.5 Haiku and the upgraded Claude 3.5 Sonnet: their knowledge cutoffs, benchmark and agentic results, human-preference win rates and safety evaluations."
review: draft
---

## What it shows

- Describes Claude 3.5 Haiku as the newest addition to the Claude family, which "achieves strong performance among models in its class", improves over its predecessor, and in many cases performs comparably to the original Claude 3.5 Sonnet and Claude 3 Opus, particularly on tasks requiring reasoning and instruction following (Section 1).
- Gives the knowledge cutoff of Claude 3.5 Haiku as July 2024 (Section 1.1).
- Reports 40.6% on SWE-bench Verified, 51.0% (retail) and 22.8% (airline) on TAU-bench pass^1, and 74% on an internal agentic coding evaluation (Tables 2, 3 and 4).
- States that Claude 3.5 Haiku launches initially as a text-only model and reports no multimodal evaluation results for it (Section 2.3), and compares it with peer models in its class: 41.6% on GPQA Diamond (0-shot CoT), 80.9% on MMLU (5-shot CoT) and 88.1% on HumanEval (0-shot) (Table 8).
- Reports human-preference win rates against a Claude 3.5 Sonnet baseline, with Claude 3.5 Haiku at 45% for coding and 57% for documents (Figure 2), and refusal rates on Wildchat and XSTest (Table 6).

## Limits

The addendum gives no parameter count, architecture, pretraining data or pretraining procedure for Claude 3.5 Haiku, and publishes no configuration file; it says nothing about weights or a licence.