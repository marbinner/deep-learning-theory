---
type: paper
title: "Solving math word problems with process- and outcome-based feedback"
authors:
  - "Jonathan Uesato"
  - "Nate Kushman"
  - "Ramana Kumar"
  - "Francis Song"
  - "Noah Siegel"
  - "Lisa Wang"
  - "Antonia Creswell"
  - "Geoffrey Irving"
  - "Irina Higgins"
year: 2022
venue: "arXiv preprint"
arxiv: "2211.14275"
summary: "Compares process- and outcome-based supervision for language models on GSM8K, trains both reward models from human labels on reasoning steps, and reports that outcome supervision reaches similar final-answer error with less data."
review: draft
---

## What it shows

- Defines the process-supervised reward model (PRM): a language model trained to predict a binary label after each reasoning step, indicating whether the steps so far are correct, with the labels from human annotations of the first major mistake (Section 2.4, Section 2.7).
- Reports that outcome-based and process-based supervision lead to similar final-answer error rates, both without reward models and with them, on GSM8K (Key results; Section 3).
- Reports that outcome-supervised reward models trained only on final-answer correctness agree with the process labels more than with their own outcome labels (85% vs. 77% averaged over all steps on the PRM validation set), which the authors caution may be domain-specific (Section 3).
- Reports that all models trained by reinforcement learning directly against final-answer correctness have high trace error, while reinforcement learning against a reward model closes much of the gap (Key results; Section 3.3).
- A purely process-based approach of supervised fine-tuning with PRM reranking reduces the state-of-the-art trace error rate on GSM8K from 14.0% to 3.4%, while its outcome-based analogue achieves 12.7% (Abstract; Section 6).

## Limits

- All experiments are on GSM8K, grade-school math word problems; the authors expect process-based and outcome-based feedback to align more closely for math than for other domains, where undesirable behaviors may help reach highly-rated outcomes (Section 4.2).
- The human-labelled dataset is small: 1560 model samples across 530 training problems, 9856 step-level binary labels (Section 2.7).
- The PRM is initialized from the ORM parameters because of the small annotated dataset (Section 2.4).