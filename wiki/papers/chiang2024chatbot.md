---
type: paper
title: "Chatbot Arena: An Open Platform for Evaluating LLMs by Human Preference"
authors: [Wei-Lin Chiang, Lianmin Zheng, Ying Sheng, Anastasios Nikolas Angelopoulos, Tianle Li, Dacheng Li, Hao Zhang, Banghua Zhu, Michael I. Jordan, Joseph E. Gonzalez, Ion Stoica]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML 2024), PMLR 235:8359-8388"
arxiv: "2403.04132"
review: draft
summary: Introduces Chatbot Arena, a crowdsourced platform on which users vote for the better answer of two anonymous language models, and ranks the models by Bradley-Terry coefficients fitted to the votes with confidence intervals.
---

## What it shows

- Describes the platform: a user asks a question, two anonymous models answer, and the user votes for the preferred answer, with a "tie" or "both are bad" option; the models' identities are revealed only after voting (Section 3.1).
- Reports 243,329 conversations from 90,051 users over 149 languages across 50 models, collected from April 2023 to January 21, 2024, with an average of 1.3 turns per conversation (Table 1).
- Fits a Bradley-Terry model to the pairwise votes, estimating the win matrix and the Bradley-Terry coefficients by reweighted maximum likelihood, with confidence intervals from a sandwich variance estimate of the logistic regression, and reports an approximate ranking that accounts for estimation uncertainty (Sections 4 and 5).
- Introduces an active sampling rule that picks the model pair by the reduction in confidence interval size it brings, and reports that it needs fewer samples than random sampling to reach the same precision on both the win matrix and the scores (Section 7.1).
- Reports a procedure for detecting anomalous users from p-values of their votes, which reaches 90% true positive and 60-70% true negative rates in a test on 25 anomalous and 25 normal users (Sections 5.1 and 7.2).
- Analyses the collected prompts with topic modelling (600 clusters) and reports that the crowdsourced votes agree with expert labels 72% to 83% of the time, close to the 79.4% and 89.8% agreement between the experts themselves (Section 6).

## Limits

The paper reports that the user base is likely biased towards LLM hobbyists and researchers, that the prompts come mainly from its online chat interface and may not reflect production or specialized use, and that the platform assesses helpfulness but not safety (Section 8). The ranking experiments replay historical votes rather than run the platform. The vote-quality study covers 160 battles labelled by two graduate-student experts.
