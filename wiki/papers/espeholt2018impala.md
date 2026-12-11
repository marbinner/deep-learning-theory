---
type: paper
title: "IMPALA: Scalable Distributed Deep-RL with Importance Weighted Actor-Learner Architectures"
authors: ["Lasse Espeholt", "Hubert Soyer", "Remi Munos", "Karen Simonyan", "Volodymyr Mnih", "Tom Ward", "Yotam Doron", "Vlad Firoiu", "Tim Harley", "Iain Dunning", "Shane Legg", "Koray Kavukcuoglu"]
year: 2018
venue: "International Conference on Machine Learning (ICML) 2018"
arxiv: "1802.01561"
summary: "Introduces IMPALA, a distributed actor-learner architecture for deep reinforcement learning, and V-trace, the off-policy correction its learner applies for the lag between the actors and the learner."
review: draft
---

## What it shows

- IMPALA decouples acting from learning: a set of actors run a local copy of the policy in their environments and send trajectories of states, actions and rewards, with the action probabilities of that copy, to one or more learners, which update the policy off-policy on batches of trajectories (Section 3).
- V-trace is an off-policy actor-critic correction built on truncated importance-sampling weights. For a fixed behaviour policy, its operator has a unique fixed point, the value function of a policy between the behaviour and target policies that the truncation level of the importance weight selects, and with the two truncation levels ordered it is a contraction under a condition on the expected weight (Appendix A, Theorem 1); the online tabular algorithm converges almost surely when all states are visited infinitely often and the stepsizes obey the Robbins–Munro conditions (Theorem 2).
- On five DeepMind Lab tasks, IMPALA reaches better final average return than A3C and is more robust across hyperparameter combinations (Section 5.2, Figure 4); it reaches a throughput of 250,000 frames per second in the distributed setting (Section 5.1, Table 1).
- A single IMPALA agent trained on all 30 DMLab-30 tasks reaches a mean capped human normalised score of 46.5%, against 23.8% for a distributed deep A3C (Section 5.3.1, Table 3), and positive transfer between tasks is reported for the multi-task agent.
- A single IMPALA agent trained on all 57 Atari games reaches a median human normalised score of 59.7%, which the paper compares with the 54.9% of its shallow A3C experts trained separately on each game (Section 5.3.2, Table 4).

## Limits

The convergence results are for a fixed behaviour policy in the operator analysis and for a tabular representation in the online case; the paper states no convergence guarantee for the deep networks it trains. Its experiments compare IMPALA and its off-policy correction with A3C, batched A2C, no correction, the ε-correction and one-step importance sampling; the [[Retrace]] algorithm is discussed in related work but is not compared. The multi-task Atari agent remains below the separately trained IMPALA experts (Section 5.3.2, Table 4).