---
type: paper
title: "Learning Latent Dynamics for Planning from Pixels"
authors: [Danijar Hafner, Timothy Lillicrap, Ian Fischer, Ruben Villegas, David Ha, Honglak Lee, James Davidson]
year: 2019
venue: "Proceedings of the 36th International Conference on Machine Learning (ICML 2019), PMLR 97:2555--2565"
arxiv: "1811.04551"
summary: Introduces PlaNet, a purely model-based agent that learns a recurrent state-space model of the environment from images and chooses actions by cross-entropy planning in its latent space.
review: draft
---

## What it shows

- Introduces [[PlaNet]], a purely model-based agent that learns the environment dynamics from image observations and chooses actions through online planning in a compact latent space (Abstract, Sections 1 and 2).
- The dynamics model is a recurrent state-space model with a deterministic recurrent path and a stochastic path; the experiments find both important for planning, and the agent does not learn without the stochastic component (Sections 3 and 5, Figure 3).
- Latent overshooting generalizes the variational bound to multi-step predictions in latent space without decoding additional images (Section 4), although the final agent using the recurrent state-space model does not require it (Appendix D).
- On six continuous-control tasks of the DeepMind Control Suite from $64 \times 64 \times 3$ images, PlaNet outperforms A3C and reaches final performance similar to D4PG on all but the finger task, with about $200$ times fewer episodes (Abstract, Section 5, Table 1).

## Limits

The paper reports no theoretical guarantee for the agent: its claims are scores on six simulated continuous-control tasks, with medians and percentiles in Figures 3 and 4 and means in Table 1, over 5 seeds and 10 trajectories, and CEM planning with the true simulator is included as an estimated upper bound. The authors list learning temporal abstraction, learning a value function beyond the planning horizon, gradient-based planning and representation learning without reconstruction as directions for future work (Section 7).
