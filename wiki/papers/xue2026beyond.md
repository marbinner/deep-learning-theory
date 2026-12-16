---
type: paper
title: "Beyond What Seems Necessary: Hidden Gains from Scaling Training-Time Reasoning Length under Outcome Supervision"
authors: ["Yihao Xue", "Allan Zhang", "Jianhao Huang", "Amit Sahai", "Baharan Mirzasoleiman"]
year: 2026
arxiv: "2602.00927"
summary: Shows theoretically and empirically that under outcome-only supervision, increasing training-time reasoning length can improve out-of-distribution performance after in-distribution performance has saturated.
review: draft
---

## What it shows

- Gives a learning-theoretic account in which training with more self-iterations changes the induced hypothesis class and can improve out-of-distribution loss while in-distribution loss stays at zero or plateaus, through stronger inductive bias and reduced reliance on shortcuts (Sections 3.1 and 3.2, Theorems 3.2, 3.3 and 3.5).
- Trains looped transformers with shared weights on a 4-hop induction task under outcome-only supervision and reports that in-distribution accuracy saturates near 100% by around 2 loops, while out-of-distribution accuracy keeps improving up to around 44 loops without loop embeddings and up to around 36 loops with them (Section 4.1, Figures 1 and 4, Appendix E.1).
- Reports the analogous phenomenon when increasing training-time token budgets during RL fine-tuning of Qwen2.5-1.5B-Instruct on math tasks: in-distribution accuracy plateaus beyond a 256-token budget while out-of-distribution accuracy keeps improving (Section 4.2, Figure 2).

## Limits

The theory is for self-iteration over a hypothesis class and does not prove the behavior of arbitrary looped transformers. The empirical section checks one synthetic 4-hop task and one RL math setting, with the source noting that shortcuts not discouraged by the regularizer could prevent the OOD gains (Section 5). The looped-transformer results are for fixed-length sequences and a looped classifier with learned positional embeddings (Appendix E.1.2).
