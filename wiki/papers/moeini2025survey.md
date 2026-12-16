---
type: paper
title: "A Survey of In-Context Reinforcement Learning"
authors: [Amir Moeini, Jiuqi Wang, Jacob Beck, Ethan Blaser, Shimon Whiteson, Rohan Chandra, Shangtong Zhang]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.07978"
summary: "Surveys pretraining methods, test-time context construction, empirical performance, theory and architectures of in-context reinforcement learning."
review: draft
---

## What it shows

- Defines in-context reinforcement learning as conditioning the policy on a context as well as the current state, with fixed parameters, and in-context improvement as the policy's performance increasing with task-related context (Section 2).
- Surveys supervised pretraining methods, including Algorithm Distillation and Decision-Pretrained Transformers, and reinforcement pretraining methods (Sections 3 and 4).
- Organizes the theory of supervised pretraining around Lin et al. (2023) and of reinforcement pretraining around regret minimization and TD-based policy evaluation (Section 7).
- Lists open problems in multi-agent RL, robotics and a theoretical account of reinforcement pretraining (Section 9).

## Limits

- The survey states that theoretical analyses of reinforcement pretraining use simplified models and simplified pretraining algorithms, and that a full account of its emergence is open (Section 9).
- It is an arXiv preprint and reports no new theorems or experiments of its own.
