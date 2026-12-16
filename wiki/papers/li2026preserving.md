---
type: paper
title: "Preserving Reasoning Diversity in Reinforcement Learning with Verifiable Rewards via Adaptive Replay"
authors:
  - Wen-Zhi Li
  - Sainyam Galhotra
  - Claire Cardie
year: 2026
venue: "arXiv preprint"
arxiv: "2610.24236"
summary: "Studies diversity loss through finite on-policy sampling, shows under-sampled correct reasoning modes rarely recover, and proposes adaptive replay of diverse base-model solutions."
review: draft
---

## What it shows

- Studies a controlled discrete analogue of RLVR: a categorical policy over 300 response states with two disjoint sets of correct modes receiving reward 1, responses in the modes initialized at logit 7 against logit 2 for the background, sampled in rollout groups and updated by a GRPO-style objective (Section 3).
- Shows that finite on-policy sampling breaks symmetry between two equally rewarded correct modes with identical initial probability: the log-ratio of their masses grows during training, and the imbalance is more severe for smaller rollout group sizes (Section 3.1, Figure 2(a)).
- Defines a mode as under-sampled when its expected number of samples per rollout group, `C_{k,t} = N P_{k,t}`, is below one. Across 900 trials varying mode sizes, KL coefficients and group sizes, 832 runs (92.4%) enter the under-sampled regime within the first 1,000 training steps, and only 2.6% of those recover to at least one expected sample per group within the subsequent 200 updates (Section 3.2, Figure 2(b)).
- Proposes Targeted Adaptive Replay (TAR): a memory bank of diverse correct base-policy solutions and a gated adaptive replay loss that activates when stored trajectories become less likely under the current policy than under the base policy (Sections 4.1–4.2).
- Reports on six mathematical reasoning benchmarks and two Qwen2.5 model scales that TAR balances reasoning and diversity better than existing diversity-preserving post-training methods and reduces forgetting of correct base-model solutions (Abstract and Sections 5.2–5.3, Figure 4).

## Limits

- The finite-sample analysis is a controlled categorical model over 300 response states, not a language model; its two correct modes and background are explicitly parameterized.
- The recovery experiment observes a fixed window of 200 updates after the first crossing below one expected sample per group and considers recovery only when at least one expected sample per group returns within that window (Section 3.2).
- The empirical evaluation of TAR is on mathematical reasoning with Qwen2.5 models; the paper studies preservation of correct base-model trajectories during RLVR training rather than whether a suppressed mode can be learned on a later task.
