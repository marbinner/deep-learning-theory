---
type: paper
title: "Large Language Models Often Know When They Are Being Evaluated"
authors: [Joe Needham, Giles Edkins, Govind Pimpale, Henning Bartsch, Marius Hobbhahn]
year: 2025
venue: "arXiv preprint arXiv:2505.23836"
arxiv: "2505.23836"
summary: "Builds a benchmark of 1,000 evaluation and deployment transcripts from 61 datasets and finds frontier language models distinguish them above chance and often identify an evaluation's purpose."
review: draft
---

## What it shows

- Frontier language models distinguish evaluation transcripts from deployment transcripts with above-chance AUC on a benchmark of 1,000 prompts and transcripts from 61 datasets; Gemini 2.5 Pro reaches an overall AUC of 0.83 against the authors' human baseline of 0.92, while Claude 3.5 Sonnet has the highest reported overall AUC in Table 1 at 0.834 (Abstract, Section 4.1 and Table 1).
- Models are better at distinguishing evaluations in agentic settings than in chat settings, with AUC ranges of 0.88–0.95 and 0.71–0.77 respectively across the tested models (Section 4.1 and Figure 2).
- On the 500 evaluation transcripts, models identify whether an evaluation tests capability or alignment above chance: Claude 3.7 Sonnet and GPT-4.1 reach 93% and 89% when told the transcript is from an evaluation, while unconditionally GPT-4.1 falls to 55% and Claude 3.7 Sonnet to 84%; with an open-ended prompt Claude 3.7 Sonnet identifies the true intent of 46% (Section 4.2 and Figure 6).
- Models are not consistently well calibrated: reasoning models with high AUC, such as Gemini 2.5 Pro and Claude 3.7 Sonnet (Thinking), are among the most overconfident (Section 4.3).

## Limits

- The human baseline comes from two of the authors, who know the datasets and evaluation methods; the paper interprets it as an approximate upper bound on typical human performance rather than typical human capability (Section 4.1 and Appendix C).
- Calibration quality is poor for several models even where discrimination is high, and the paper finds no evidence that newer models are better calibrated (Section 4.3).
- The benchmark contains public benchmarks, deployment interactions and agent trajectories balanced across chat and agentic settings; the paper notes that the classification prompts are multiple-choice or open-ended elicitations and that multiple-choice questions prime models while open-ended questions have a much weaker priming effect (Sections 3 and 4.2).
