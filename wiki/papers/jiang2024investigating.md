---
type: paper
title: "Investigating Data Contamination for Pre-training Language Models"
authors: [Minhao Jiang, Ken Ziyu Liu, Ming Zhong, Rylan Schaeffer, Siru Ouyang, Jiawei Han, Sanmi Koyejo]
year: 2024
venue: arXiv preprint
arxiv: "2401.06059"
summary: Pre-trains a series of GPT-2 models from scratch on corpora deliberately contaminated with evaluation data, to measure how text and ground-truth contamination, its repetition and n-gram filtering change benchmark performance.
review: draft
---

## What it shows

- Adding the input texts of the SST-2, MMLU, CNN/DailyMail and SQuAD evaluation samples to the pre-training corpus of GPT-2-small raises its scores on those benchmarks, and adding the prompts and ground-truth answers with them raises them further (Section 4.1, Tables 2 and 3).
- Repeating the evaluation data in the corpus many times makes performance rise and then fall: a U-shaped curve with a decline from about 10 repetitions on three of the four benchmarks, and on CNN/DailyMail the ROUGE scores keep rising while the UniEval scores fall (Section 4.2, Figure 1).
- The effect of ground-truth contamination persists at GPT-2-large scale on a larger corpus with a contamination factor of 60 (Section 4.4, Table 4).
- Filtering documents flagged as contaminated by n-gram overlap or by Llama 2's definition does not reliably lower the benchmark scores: with more than 30% of tokens removed, performance is comparable to the clean-corpus model, which the paper reads as the definitions misidentifying contamination (Section 4.3, Figure 2).
- Splitting the evaluation data into "clean" and "dirty" categories under Llama 2's definition does not show the contaminated models doing better on the dirty category, so the paper argues that evaluation-level analysis is insufficient to show a model is immune to contamination (Section 4.5, Table 5).
- On the AG News dataset, adding the contamination does not significantly enhance performance, which the appendix reports as a case where the U-shape does not hold (Appendix C).

## Limits

- The models are GPT-2-small (124M) and GPT-2-large (774M), pre-trained on a subsampled 3.3B- and 19.8B-token Pile corpus; the paper itself says the architecture is small because pre-training from scratch is expensive.
- The benchmarks are chosen because they are easy enough for GPT-2: "the more difficult datasets are likely too challenging for GPT-2 series models" (Section 3.2).
- The paper observes and measures; it offers no theory of why contamination raises scores, only a hypothesis for why the ground truth adds less than the text on SST-2 (Section 4.1).
- The n-gram definitions analysed are PaLM's and Llama 2's; the paper does not test other definitions.
