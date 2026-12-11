---
type: paper
title: "Back to Basics: Revisiting REINFORCE Style Optimization for Learning from Human Feedback in LLMs"
authors: ["Arash Ahmadian", "Chris Cremer", "Matthias Gallé", "Marzieh Fadaee", "Julia Kreutzer", "Olivier Pietquin", "Ahmet Üstün", "Sara Hooker"]
year: 2024
venue: "Proceedings of the 62nd Annual Meeting of the Association for Computational Linguistics (Volume 1: Long Papers), 2024"
arxiv: "2402.14740"
doi: 10.18653/v1/2024.acl-long.662
summary: "Compares REINFORCE and REINFORCE leave-one-out with PPO, DPO and RAFT for learning language models from human preferences, and finds the simpler policy-gradient methods better in its experiments."
review: draft
---

## What it shows

- In the reinforcement-learning stage of RLHF, it models the whole generation as a single action and the prompt as the only state, so that the reward is attributed to the complete sequence (Section 3.3).
- It defines REINFORCE leave-one-out (RLOO) with $k$ online samples per prompt: each sample's return is compared with the mean return of the other $k-1$ samples, and the updates of the $k$ samples are averaged (Section 2.3).
- On TL;DR Summarize with Pythia-6.9B and on Anthropic-HH with Pythia-6.9B and Llama-7B, RLOO reaches higher final win-rates than PPO, DPO and REINFORCE with a moving-average baseline, and than RAFT with the same number of samples (Section 5.2, Table 1).
- Removing the clipping and the loss normalization of PPO does not degrade its performance in these experiments (Section 3.2 and the caption of Figure 1).
- Models that treat the whole generation as one action, REINFORCE with a baseline and RLOO, consistently outperform PPO and Vanilla PG, which model partial completions (Sections 3.3 and 5.1, Figure 2).
- RLOO is less sensitive than RAFT to the weight of the KL penalty and to added reward noise (Section 5.2.2, Figures 5 and 6).

## Limits

- The win-rates are simulated with GPT-4 as a proxy for human evaluation, and the paper does not measure their correlation with final human preference judgements (Section 7).
- It does not study reward-model over-optimization (Section 7).
- It explores the leave-one-out baseline only where the full generation is one action, and says that the single-token-action setting is left out of its experiments (Section 7).