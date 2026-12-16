---
type: paper
title: "Beyond Pass@k: Breadth-Depth Metrics for Reasoning Boundaries"
authors:
  - "Marius Dragoi"
  - "Ioana Pintilie"
  - "Florin Gogianu"
  - "Florin Brad"
year: 2025
venue: "arXiv preprint"
arxiv: "2510.08325"
summary: "Defines Cover@tau, the fraction of tasks solved with per-trial success probability at least tau, and expresses Pass@k as a Beta-weighted average of it."
review: draft
---

## What it shows

- Defines Cover@tau as the fraction of tasks whose per-trial success probability is at least a threshold tau (Section 4, Definition 2).
- Proves that Pass@k is the integral of Cover@tau against the Beta(1, k) density k(1 - tau)^(k - 1) (Section 5, Proposition 1 and Corollary 1), and notes that as k grows the weight concentrates at tau = 0, so the limit is the fraction of tasks with nonzero success probability (Remark 2).
- Shows that dominance in Cover@tau implies dominance in Pass@k for every k, while the converse can fail (Proposition 2 and Figure 2).
- Evaluates base and RLVR models on OMEGA and Reasoning Gym tasks and reports that rankings change with the reliability threshold tau (Section 6, Table 1).

## Limits

The paper notes that its metric still checks only the final answer and not the soundness of the reasoning trace (Section 7). The experiments train on the listed OMEGA and Reasoning Gym tasks with the stated hyperparameters and evaluate on their test splits (Section 6.1).
