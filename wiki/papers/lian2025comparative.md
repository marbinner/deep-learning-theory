---
type: paper
title: "Comparative Analysis and Parametric Tuning of PPO, GRPO, and DAPO for LLM Reasoning Enhancement"
authors: ["Yongsheng Lian"]
year: 2025
venue: "arXiv preprint"
arxiv: "2512.07611"
summary: "A systematic comparison of PPO, GRPO and DAPO for LLM reasoning, with a parametric tuning of group size and KL-penalty coefficient; it finds that DAPO's Dynamic Sampling component does not improve performance in its setting."
review: draft
---

## What it shows

- In a controlled transfer-learning evaluation, models fine-tuned first on the Countdown Game and then assessed on general-purpose reasoning benchmarks: RL-trained models outperform their base models on every task, with the degree of improvement differing by benchmark (abstract).
- Increasing the group size in GRPO and DAPO leads to more stable training dynamics and higher accuracy; the impact of the KL-penalty coefficient is non-monotonic (abstract).
- The Dynamic Sampling (DS) component in DAPO does not improve performance in its setting: the best overall results are achieved with DAPO when DS is disabled (abstract).

## Limits

Only the abstract was opened for this note; the full text was not read, and the setting of the comparison (models, sizes, number of runs) is not stated in the abstract.
