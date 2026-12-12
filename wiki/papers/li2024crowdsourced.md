---
type: paper
title: "From Crowdsourced Data to High-Quality Benchmarks: Arena-Hard and BenchBuilder Pipeline"
authors: [Tianle Li, Wei-Lin Chiang, Evan Frick, Lisa Dunlap, Tianhao Wu, Banghua Zhu, Joseph E. Gonzalez, Ion Stoica]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267:34209-34231"
arxiv: "2406.11939"
review: draft
summary: Introduces BenchBuilder, a pipeline that curates hard prompts from crowd-sourced chat data, and Arena-Hard-Auto, a benchmark of 500 such prompts on which an LLM judge scores models against a baseline.
---

## What it shows

- Introduces BenchBuilder, an automated pipeline that filters and samples prompts from a large crowd-sourced pool by an LLM quality score over seven qualities, after clustering their embeddings into topics, and keeps only high-scoring prompts from high-scoring clusters (Section 4.1).
- Applies it to 200,000 prompts from Chatbot Arena to build Arena-Hard-Auto: 500 prompts sampled two at a time from 250 of more than 500 high-quality topic clusters, after discarding prompts scored below 6 and clusters whose mean score is below 5 (Section 4.2).
- Scores a model by pairwise comparison with a baseline model, in which an LLM judge rates the two answers on a 5-point Likert scale, each prompt is judged in both answer orders, and the outcomes are aggregated with a Bradley-Terry model into a win rate with a bootstrapped confidence interval (Section 5).
- Proposes separability with confidence, agreement with confidence and the pair rank Brier score as measures of a benchmark, and reports that Arena-Hard-Auto separates model pairs with non-overlapping confidence intervals 87.4% of the time, against 22.6% for MT-Bench and 83.2% for AlpacaEval 2.0 LC, and agrees with the Chatbot Arena ranking with a confidence agreement of 90.9% (Sections 3 and 6.2, Table 1).
- Reports that, against Chatbot Arena's English hard-prompt ranking and with style control on both sides, Arena-Hard-Auto's confidence agreement is 98.6% (Table 3, Section 6.5).
- Reports a confidence agreement of 98.6% and a Spearman correlation of 96.7% with the Chatbot Arena English hard-prompt leaderboard without style control (Section 6.3, Table 9).
- Proposes controlling for answer length and markdown density in the Bradley-Terry fit, and reports that this neutralizes the advantage that instructing a model to be verbose or to use heavy markdown otherwise brings (Section 6.5, Table 5).
- Proposes an ensemble of judges (GPT-4-Turbo and Gemini-1.5-Pro), which the paper reports to have higher agreement and separability than either judge alone (Section 6.6, Table 4).
- Applies the same pipeline to 150,000 WildChat prompts to build Wild-Hard-Auto and reports that it separates models and agrees with human preference better than a random sample of the same source (Section 6.4, Table 2).

## Limits

The paper reports that Arena-Hard-Auto covers neither multi-turn nor non-English interaction, and that its quality criteria may skew the prompts towards technical domains (Section 7). The reference human ranking is the Chatbot Arena leaderboard on one date, 2024/04/13, over a set of 20 models (Section 6.1), so the reported alignment is measured on that ranking and those models. The judge is an LLM whose verdicts the paper measures against that ranking, and the paper reports self-bias: GPT models receive slightly higher average rankings than the human preference gives them, and Claude models lower (Section 6.6).
