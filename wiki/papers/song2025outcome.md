---
type: paper
title: "Outcome-based Exploration for LLM Reasoning"
authors:
  - Yuda Song
  - Julia Kempe
  - Remi Munos
year: 2025
venue: "arXiv preprint"
arxiv: "2509.06941"
summary: "Views RL post-training as sampling, reports transfer of diversity degradation from solved to unsolved math questions, and proposes outcome-based exploration bonuses that mitigate collapse."
review: draft
---

## What it shows

- Views RL post-training as a sampling process: at epoch `t` the algorithm draws `n` trajectories per training question, and compares the resulting `k = nt` samples with `k` samples from the base model (Section 2.2).
- Reports on Llama-3.1-8B-Instruct and Qwen-2.5-7B-Base trained with on-policy GRPO on MATH and a subsampled DAPO medium set that RL eventually solves fewer questions than the base model at the same number of samples, and that the diversity degradation on solved questions transfers to unsolved questions, which the paper calls the transfer of diversity degradation (Section 2.2, Figure 2).
- Observes that diversity can be measured through the final answer space on verifiable domains, where the base model's answer support has fewer than 50 answers on average at a large sample budget (Section 2.2).
- Proposes outcome-based exploration algorithms: historical exploration with UCB-style bonuses on final answers, refined variants, and batch exploration that penalizes within-batch repetition. Experiments on the same two models and competition math benchmarks report better accuracy and test-time diversity than the GRPO baseline (Sections 3 and 4, Abstract).
- Introduces a bandit model called outcome-based bandits in its theoretical analysis (Abstract, Section 4.2 and Appendix A).

## Limits

- The empirical results concern mathematical reasoning with two model families and the easy, medium and hard training sets of Section 2.1; diversity is measured through distinct final answers checked by `math_verify`, not through the diversity of reasoning traces or semantic strategies.
- The measurement of transfer is on unsolved questions during the same training run on the training set; the paper does not test whether a strategy suppressed during training can be learned later on a different task.
- The theoretical analysis treats outcome-based bandits rather than full language-model policy optimization with token-level dependencies (Appendix A).
