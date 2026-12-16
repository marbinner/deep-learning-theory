---
type: paper
title: "V-MPO: On-Policy Maximum a Posteriori Policy Optimization for Discrete and Continuous Control"
authors: [H. Francis Song, Abbas Abdolmaleki, Jost Tobias Springenberg, Aidan Clark, Hubert Soyer, Jack W. Rae, Seb Noury, Arun Ahuja, Siqi Liu, Dhruva Tirumala, Nicolas Heess, Dan Belov, Martin Riedmiller, Matthew M. Botvinick]
year: 2019
venue: "arXiv preprint"
arxiv: "1909.12238"
summary: "Introduces V-MPO, an on-policy adaptation of maximum a posteriori policy optimization that performs policy iteration with a learned state-value function and constrained updates."
review: draft
---

## What it shows

- Introduces V-MPO, an on-policy adaptation of Maximum a Posteriori Policy Optimization (MPO) that performs policy iteration based on a learned state-value function (Abstract; Section 1).
- Describes the method as approximate policy iteration with three steps: generate trajectories from a fixed target policy, evaluate that policy by learning a state-value function and estimating advantages, and update the parametric policy by first constructing a nonparametric target distribution subject to a sample-based KL constraint and then partially moving the policy toward it under a KL constraint (Section 4, Section 4.2).
- Reports that V-MPO surpasses previously reported scores on the Atari-57 and DMLab-30 multi-task benchmarks without importance weighting, entropy regularization or population-based tuning, and that it applies to discrete and continuous action spaces, including a 22-degree-of-freedom simulated humanoid from state observations and a 56-degree-of-freedom humanoid from pixel observations (Abstract).

## Limits

The paper's evidence in the abstract and introduction is empirical benchmark performance on Atari-57, DMLab-30, continuous-control humanoid tasks and OpenAI Gym tasks; no theoretical convergence guarantee is stated in those sections (Abstract; Section 1).
