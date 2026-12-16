---
type: paper
title: "Understanding the Emergence of Seemingly Useless Features in Next-Token Predictors"
authors: ["Mark Rofin", "Jalal Naghiyev", "Michael Hahn"]
year: 2026
venue: "ICLR 2026"
arxiv: "2603.14087"
summary: "Decomposes next-token-prediction gradients into direct, pre-cached, and shared components and argues that pre-caching and circuit sharing let transformers learn features useless for the immediate next token."
review: draft
---

## What it shows

- Identifies three gradient contribution paths for a learned residual-stream feature: direct learning from the immediate next-token loss, pre-caching from losses at later positions through attention, and circuit sharing through parameters used at other positions, and proves the three sum to the total loss gradient (Section 3.1, Proposition 3.1).
- Argues that pre-caching and circuit sharing let the token distribution at positions later than $i+1$ influence representations at position $i$, enabling features that are NTP-useless for the next token (Section 1 and Section 3.3).
- Validates the picture with myopic and untied-training ablations on toy tasks and with a myopic-training ablation on OthelloGPT: disabling pre-caching and circuit sharing substantially reduces the probing performance for features that are NTP-useless until a later token on the toy tasks, and a myopic OthelloGPT learns the board-cell features less robustly (Sections 3.2, 4.1-4.2, and Appendix E.2).
- Applies the influence-decomposition method to a small language model and a pretrained LLM, reporting in the pretrained LLM that features with extremely high or low influence on future tokens tend to relate to formal reasoning domains such as code (Sections 4.3 and 5).

## Limits

- The gradient decomposition is exact, but attributing feature emergence to its components uses a first-order approximation and Adam-aware influence estimate; the ablations measure trained GPT-2-like transformers and selected tasks rather than all architectures.
- The paper explains how features useful for later tokens can emerge during next-token training; it does not prove that training recovers the minimal predictive state of a hidden Markov process or characterize when it does so.
- Myopic and untied ablations change the training signal and can remove other useful circuits, so their degradation is evidence for the mechanism rather than a complete causal characterization.
