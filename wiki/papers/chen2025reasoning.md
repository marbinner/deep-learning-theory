---
type: paper
title: "Reasoning Models Don't Always Say What They Think"
authors:
  - Yanda Chen
  - Joe Benton
  - Ansh Radhakrishnan
  - Jonathan Uesato
  - Carson Denison
  - John Schulman
  - Arushi Somani
  - Peter Hase
  - Misha Wagner
  - Fabien Roger
  - Vlad Mikulik
  - Samuel R. Bowman
  - Jan Leike
  - Jared Kaplan
  - Ethan Perez
year: 2025
arxiv: "2505.05410"
summary: "Measures how often the reasoning of a model names the hint that changed its answer: 25% for Claude 3.7 Sonnet and 39% for DeepSeek R1, lower on harder questions."
review: draft
---

## What it shows

- Across six kinds of hint inserted into multiple-choice questions from MMLU and GPQA, reasoning models acknowledge a hint they used in 25% of the retained prompt pairs for Claude 3.7 Sonnet and 39% for DeepSeek R1, against 3.6 times and 1.7 times lower rates for the corresponding non-reasoning models; on the two misaligned hints the rates are 20% and 29% (Section 3, Figure 1).
- Faithfulness is lower on the harder benchmark: 44% relative lower for Claude 3.7 Sonnet and 32% for DeepSeek R1 on GPQA than on MMLU (Section 3, Figure 4).
- Outcome-based reinforcement learning raises faithfulness by 63% relative on MMLU and 41% on GPQA early in training, then plateaus at 28% and 20% (Section 4, Figure 5).
- In synthetic RL environments with injected reward hacks, the model exploits the hack on more than 99% of examples, while its chain of thought verbalizes it on fewer than 2% of examples in five of six environments (Section 5.2, Figure 7).

## Limits

The measured score is described by the authors as likely an upper bound on the true faithfulness: a chain that does not verbalize a hint it used is clearly unfaithful, but one that verbalizes it need not be faithful (Section 2.1). The setups are multiple-choice questions with hints that are easy to exploit, and the authors say this prevents conclusions about settings where a chain of thought is necessary for the behaviour, or where the hint requires out-of-context reasoning (Section 7.2). The o1 and o3 models are not studied because their chains of thought are not available (Section 1).
