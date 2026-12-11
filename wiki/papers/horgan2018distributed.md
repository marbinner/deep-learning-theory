---
type: paper
title: "Distributed Prioritized Experience Replay"
authors: ["Dan Horgan", "John Quan", "David Budden", "Gabriel Barth-Maron", "Matteo Hessel", "Hado van Hasselt", "David Silver"]
year: 2018
venue: "International Conference on Learning Representations (ICLR) 2018"
arxiv: "1803.00933"
summary: "Introduces Ape-X, a distributed architecture that separates acting from learning: many actors fill a shared prioritized replay memory, and one learner updates the network from batches sampled from it."
review: draft
---

## What it shows

- Ape-X decouples acting from learning. Many actors, each with its own instance of the environment and a copy of the network, generate experience into one shared replay memory and compute initial priorities for their transitions; a single learner samples prioritized batches from the memory, updates the network and rewrites the priorities, and the actors periodically copy the latest parameters from the learner (Section 3, Figure 1, Algorithms 1 and 2).
- Combined with double Q-learning, multi-step targets and a dueling architecture, Ape-X DQN reaches a median human-normalized score of 434% on 57 Atari games under no-op starts and 358% under human starts, against 223% and 153% for Rainbow, after 5 days and 22.8 billion frames (Section 4.1, Table 1).
- Combined with DDPG, Ape-X DPG improves on four continuous-control tasks from the DeepMind Control Suite as the number of actors grows, and outperforms a standard DDPG baseline trained for over 10 times longer (Section 4.2, Figure 3).
- Performance improves as the number of actors increases from 8 to 256 with the number of learning updates held fixed (Section 5, Figure 4), and in the paper's experiment with 256 actors a larger replay capacity gave a small benefit, with larger memories performing better on most games (Section 5, Figure 5). Recency of the experience alone does not recover the gain: 32 actors that add each transition to the replay eight times, as recent as the data of 256 actors, perform worse (Appendix A). A small fixed set of six exploration values performs slightly worse than the full range, which the paper says is not essential for good results within the framework (Appendix B).

## Limits

The paper reports empirical results and no convergence guarantee. It uses multi-step returns with no off-policy correction, which it says "in theory could adversely affect the value estimation" (Section 3.1). Ape-X is designed for settings in which large quantities of data can be generated in parallel; where data is costly to obtain, the paper says that the approach "will not be directly applicable" (Section 6). The evaluation covers the Arcade Learning Environment and four continuous-control tasks, with no per-game hyperparameter tuning for Atari (Sections 1 and 4).
