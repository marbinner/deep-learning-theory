---
type: paper
title: "ProRL: Prolonged Reinforcement Learning Expands Reasoning Boundaries in Large Language Models"
authors:
  - "Mingjie Liu"
  - "Shizhe Diao"
  - "Ximing Lu"
  - "Jian Hu"
  - "Xin Dong"
  - "Yejin Choi"
  - "Jan Kautz"
  - "Yi Dong"
year: 2025
venue: "arXiv preprint"
arxiv: "2505.24864"
summary: "Trains a 1.5B reasoning language model with prolonged reinforcement learning using KL control, reference-policy resets and diverse verifiable tasks, and reports pass@k gains over its base model on many tasks."
review: draft
---

## What it shows

- Introduces ProRL: GRPO with DAPO's decoupled clipping and dynamic sampling, a KL penalty to a reference policy, periodic resetting of the reference policy and optimizer state, and training on 136K verifiable problems in mathematics, code, STEM, logic puzzles and instruction following (Sections 2 and 3.1, Appendix D).
- Trains Nemotron-Research-Reasoning-Qwen-1.5B for more than 2k steps from DeepSeek-R1-Distill-Qwen-1.5B and reports pass@1 and pass@16 improvements that continue with training (Sections 3.3 and 3.4, Tables 1 to 3).
- Evaluates to $k=256$ and reports: tasks where the base model already has high pass@128 tend to show little or negative gain after RL, while tasks where the base model has low pass@128 tend to show larger gains; some benchmarks improve persistently with prolonged training, especially code, and some math benchmarks lose pass@128 while gaining pass@1 (Sections 4.1 and 4.2, Figures 3 and 4).
- Reports that on out-of-distribution Reasoning Gym task boxnet, where the base model produces no verified solution, the ProRL model solves the task, with gains growing from an intermediate checkpoint to the final one (Section 4.3, Figure 5).
- Reports increased creativity index of responses relative to a pretraining corpus as evidence of novel reasoning trajectories (Sections 1 and 4.1).

## Limits

The paper says its evaluation at 256 samples is limited: it randomly selects 18 of 96 Reasoning Gym tasks and re-runs the other benchmarks because of compute limits (Section 4). Its novelty measure is the Creativity Index, which measures the amount of overlap of a trajectory with a pretraining corpus (Sections 1 and 4.1). The training begins from the well-initialized checkpoint DeepSeek-R1-Distill-Qwen-1.5B, which the paper describes as already capable of generating coherent chains of thought (Section 2.3.1).
