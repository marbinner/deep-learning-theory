---
type: paper
title: "Uniform-Correct Policy Optimization: Breaking RLVR's Indifference to Diversity"
authors:
  - Anamika Lochab
  - Bolian Li
  - Ruqi Zhang
year: 2026
venue: "arXiv preprint"
arxiv: "2605.00365"
summary: "Shows that the RLVR objective is indifferent to the distribution over correct solutions and that on-policy GRPO sampling amplifies asymmetries, then proposes a uniformity penalty on correct outputs."
review: draft
---

## What it shows

- Shows that with the KL coefficient set to zero, the RLVR objective maximizes the total probability mass placed on verifier-accepted correct outputs, and says nothing about how that mass is distributed among them (Section 3.1 and Section 4.1, Equations 1–2).
- Proves in Theorem 4.1 that any policy whose support lies in the correct set of outputs attains the maximum objective value 1 and is a global maximizer; Remark 4.1 notes that collapsed, uniform-correct and any mixture supported on correct outputs are stationary points with the same value, so the objective provides no gradient signal distinguishing them (Section 4.1).
- Formalizes a collapse mechanism for GRPO under on-policy sampling: sampling counts are binomial, expected gradient contribution scales with the current probability of a correct solution, the expected change in the log-probability ratio of two correct solutions is positive in the direction of the already more probable one, and a solution whose probability is much below the reciprocal of the batch size has small probability of appearing in a batch (Section 4.2, Proposition 4.1, Theorems 4.2–4.3 and Corollary 4.1).
- Validates the four-stage collapse mechanism in a controlled finite discrete RLVR environment with three correct outputs and a softmax policy, where the whole distribution is observable (Section 4.3, Figure 1).
- Characterizes the Uniform-Correct Policy, which puts all mass on correct outputs and spreads it evenly, as optimal under robustness to disabling a subset of correct outputs and under entropy-regularized optimality; proposes Uniform-Correct Policy Optimization (UCPO), adding a conditional uniformity penalty to GRPO, and reports improved Pass@$K$ and diversity with competitive Pass@1 on three 1.5B–7B models and five math benchmarks (Abstract and Sections 5–6).

## Limits

- The theoretical analysis focuses on the unregularized RLVR objective with KL coefficient zero, and the paper notes that its analysis isolates collapse from the advantage-maximization term rather than reference regularization (Section 2.1 footnote and Section 3.1).
- The collapse dynamics are derived under GRPO-style on-policy group sampling with a finite output space, and the controlled experiment uses a small discrete softmax policy rather than a language model (Sections 4.2–4.3).
- The experiments reported in the abstract and introduction are on three models between 1.5B and 7B parameters and five mathematical reasoning benchmarks; the paper does not test whether a suppressed correct strategy needed on a later task can be recovered.
