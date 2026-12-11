---
type: paper
title: "Let's Think Dot by Dot: Hidden Computation in Transformer Language Models"
authors:
  - Jacob Pfau
  - William Merrill
  - Samuel R. Bowman
year: 2024
venue: arXiv preprint
arxiv: "2404.15758"
summary: "Shows that a small transformer trained on 3SUM reaches perfect accuracy with meaningless filler tokens where immediate answering fails, so intermediate tokens can supply computation that their content does not describe."
review: draft
---

## What it shows

- A 34M-parameter Llama transformer with 4 layers, 384 hidden units and 6 heads, trained on the 3SUM task with next-token prediction, reaches 100% accuracy on length-12 instances when the intermediate tokens are repeated dots, while the same model trained to answer immediately stays at 66% (Section 4.2, Figure 2).
- On 2SUM-Transform, filler tokens recover 90% of the benefit of chain-of-thought tokens over the immediate-answer baseline: 93.6% against 95.1% for chain of thought and 78.7% for no intermediate tokens (Section 5, Table 1).
- Fine-tuning only the last attention layer on a frozen model shows that the filler-token representations carry task-relevant computation: accuracy improves monotonically as more filler tokens are available, and the control task on which immediate answering already succeeds gets 100% accuracy from 2% of the filler tokens (Section 4.2, Figure 4).
- Learning to use filler tokens needs dense supervision: training on filler-token sequences alone stays at about 71% accuracy, the level of immediate answering, and training on instance-adaptive chain-of-thought sequences does not transfer to filler tokens (Section 4.3, Figure 6).

## Limits

The experiments are on synthetic tasks with hard-coded multi-hot input embeddings, not on natural language, and the model is a 34M-parameter transformer trained from scratch (Sections 3.1 and 4.1). The paper states that commercial language models do not gain from filler tokens on common question-answering and mathematics benchmarks (Section 1). The authors argue that filler tokens stay within the circuit class `TC0` even in polynomial number, so they extend what a transformer computes only inside that class (Section 1).