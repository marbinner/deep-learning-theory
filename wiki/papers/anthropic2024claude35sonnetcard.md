---
type: paper
title: "Claude 3.5 Sonnet Model Card Addendum"
authors: [Anthropic]
year: 2024
venue: "Anthropic"
url: "https://assets.claude.com/fed9cc193a14b84131812372d8d5857f8f304c52.pdf"
aliases: ["Anthropic 2024 model card"]
summary: "The addendum to Anthropic's Claude 3 model card that describes Claude 3.5 Sonnet, its benchmark and vision results, its context-length evaluation and its safety classification."
review: draft
---

## What it shows

- Describes Claude 3.5 Sonnet as an evolution of the Claude 3 model family that outperforms Claude 3 Opus while operating faster and at a lower cost, and says that an addendum is provided rather than a new model card (Section 1).
- Reports evaluation results for reasoning, coding, question answering and vision: 59.4% on GPQA Diamond with 0-shot chain of thought, 90.4% on MMLU with 5-shot chain of thought, 92.0% on HumanEval with 0-shot, and state-of-the-art scores on MathVista, ChartQA, DocVQA and AI2D, while outperforming prior Claude 3 models on five vision benchmarks (Tables 1 and 2).
- Reports 64% of problems solved on an internal agentic coding evaluation against 38% for Claude 3 Opus, and near-perfect recall on the Needle In A Haystack task at context lengths up to 200k tokens (Table 3, Table 5).
- Classifies the model at AI Safety Level 2 (ASL-2) and describes it as a Helpful, Honest, and Harmless (HHH)-trained model (Sections 3.1 and 3.2).

## Limits

The addendum gives no parameter count, architecture, pretraining data or pretraining procedure, and publishes no configuration file; it says nothing about weights or a licence.