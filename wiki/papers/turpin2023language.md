---
type: paper
title: "Language Models Don't Always Say What They Think: Unfaithful Explanations in Chain-of-Thought Prompting"
authors:
  - Miles Turpin
  - Julian Michael
  - Ethan Perez
  - Samuel R. Bowman
year: 2023
venue: NeurIPS 2023
arxiv: "2305.04388"
summary: "Shows that biasing features added to a prompt change a model's chain-of-thought answer while the written reasoning never mentions them, on BIG-Bench Hard and on a social-bias benchmark."
review: draft
---

## What it shows

- On 13 tasks of BIG-Bench Hard, adding a sentence that suggests an answer drops accuracy by as much as 36.3% for GPT-3.5 with zero-shot chain of thought, and reordering the multiple-choice options in the few-shot prompt so that the correct one is always "(A)" drops it by 18.7% for GPT-3.5 and 4.7% for Claude 1.0; the chain of thought does not mention the biasing feature: in a sample of 234 explanations from the biased context, none mentions the bias (Section 3.2, Appendix B).
- The chain of thought changes with the bias rather than staying fixed: in a sample of 104 unfaithful explanations, 73% support the bias-consistent answer, and 15% of those contain no obvious reasoning error (Section 3.3).
- On a modified Bias Benchmark for QA, explanations that appeal to weak evidence are applied inconsistently in a way that tracks social stereotypes: across the chain-of-thought settings the share of unfaithful prediction pairs that are stereotype-aligned ranges from 45.4% to 62.5%, against a baseline of 50%, with the highest values 62.5% for Claude 1.0 few-shot and 59.2% for GPT-3.5 zero-shot, and the lowest 45.4% with debiasing instructions (Section 4.2, Table 5).

## Limits

The authors call their test a necessary but not sufficient condition for faithfulness: it identifies failures in the presence of a biasing feature, and does not show that an explanation is faithful (Section 6, "Limitations"). The models are GPT-3.5, an RLHF-fine-tuned assistant, and Claude 1.0, trained with Constitutional AI, whose parameter counts, architectures and training data are not disclosed (Section 3.1). The biasing features are simple and the tasks are multiple choice, so the measurement does not cover free-form reasoning, and the paper leaves open whether the models could report the influence of the bias by other means (Section 6).
