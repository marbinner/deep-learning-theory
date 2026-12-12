---
type: paper
title: "Rainbow: Combining Improvements in Deep Reinforcement Learning"
authors: ["Matteo Hessel", "Joseph Modayil", "Hado van Hasselt", "Tom Schaul", "Georg Ostrovski", "Will Dabney", "Dan Horgan", "Bilal Piot", "Mohammad Azar", "David Silver"]
year: 2018
venue: "Proceedings of the AAAI Conference on Artificial Intelligence (AAAI 2018), volume 32"
arxiv: "1710.02298"
doi: 10.1609/aaai.v32i1.11796
summary: "Combines six extensions of DQN — double Q-learning, prioritized replay, dueling networks, multi-step returns, distributional RL and Noisy Nets — into the agent Rainbow, studied on 57 Atari 2600 games with ablations."
review: draft
---

## What it shows

- **The integrated agent.** Rainbow is the combination of the six extensions of DQN the paper selects — double Q-learning, prioritized replay, the dueling network architecture, multi-step learning, distributional reinforcement learning (the categorical algorithm of [2017], known as C51 in this wiki) and Noisy Nets — into a single agent (Section "The Integrated Agent"). Its loss is the KL divergence between the projected multi-step target return distribution and the network's, its bootstrap action is selected by the online network and evaluated by the target network (double Q-learning), its priorities are proportional to the KL loss raised to a power, its architecture is a dueling network adapted to return distributions with noisy linear layers throughout, and exploration is the noise of Noisy Nets with an exploration rate of $0$ (Section "Hyper-parameter tuning").
- **State-of-the-art on Atari 2600.** On the 57 games of the Arcade Learning Environment, trained for 200M frames with one set of hyper-parameters, Rainbow matches DQN's final performance after 7M frames, surpasses the final performance of every baseline it compares to (A3C, DQN, DDQN, Prioritized DDQN, [[Dueling DQN|Dueling DDQN]], Distributional DQN, Noisy DQN) within 44M frames, and reaches substantially improved final performance: a median human-normalized score of 223% with no-op starts and 153% with human starts (Section "Analysis", Figures 1 and 2, Table 2).
- **Ablations.** Removing prioritized replay or multi-step learning causes a large drop in median performance — the two most crucial components — and the full agent beats either ablation in 53 of 57 games; the distributional component ranks immediately below, with no difference in the first 40M frames and a lag after it; Noisy Nets improve the median; dueling shows no significant difference in median performance and double Q-learning only a limited one; both help or harm game by game. With the clipped value support $[-10,10]$ the actual returns are often higher than $10$ and fall outside the support, which leads to underestimated returns rather than overestimations; the paper hypothesizes that the clipping counteracts the overestimation bias of Q-learning (Section "Analysis", Figures 3 and 4).

## Limits

- The experiments are measurements on the 57 games of the Atari 2600 benchmark with reward clipping, fixed action repetition and frame stacking, one hyper-parameter setting for all games, and no convergence guarantee: the paper states no theory for the integrated agent.
- The paper says the components are "largely complementary" (Section "Introduction"); its ablation study reports no significant difference in median performance for dueling and only a limited one for double Q-learning (Section "Analysis").
- The double Q-learning analysis is a hypothesis of the authors about the value clipping, not a result: it says the importance of double Q-learning "may increase if the support of the distributions is expanded".
- The arXiv record of the paper says "Under review as a conference paper at AAAI 2018"; the published version is in the Proceedings of the AAAI Conference on Artificial Intelligence, volume 32, 2018 (DOI 10.1609/aaai.v32i1.11796).
