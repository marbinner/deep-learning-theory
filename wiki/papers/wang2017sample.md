---
type: paper
title: "Sample Efficient Actor-Critic with Experience Replay"
authors: ["Ziyu Wang", "Victor Bapst", "Nicolas Heess", "Volodymyr Mnih", "Rémi Munos", "Koray Kavukcuoglu", "Nando de Freitas"]
year: 2017
venue: "ICLR 2017"
arxiv: "1611.01224"
summary: "Introduces ACER, an off-policy actor-critic that learns from experience replay with truncated importance weights and a trust region, and evaluates it on 57 Atari games and six continuous control tasks."
review: draft
---

## What it shows

- ACER, an actor-critic with experience replay that estimates the action value with Retrace and estimates the off-policy policy gradient with truncated importance weights and a bias-correction term (Section 3, Equations (5)–(9)).
- A trust region step that constrains the linearized KL divergence of the average policy distribution from the policy distribution, rather than constraining the updated policy to stay close to the current policy, is solved in closed form in the space of the statistics of the distribution, and is then back-propagated to the parameters (Section 3.3, Equations (11)–(12)).
- Stochastic dueling networks for continuous actions, which output a stochastic estimate of the action value and a deterministic estimate of the state value that are consistent with each other, together with a target for the state value derived by the same truncation and bias correction (Section 5.1, Equations (13)–(14)).
- On the 57 Atari games, replay increases sample efficiency; with trust region updating and enough replay, ACER can match the performance of the best DQN agents, and its performance nearly matches that of the state-of-the-art deep Q-networks with prioritized replay on Atari, while it is more sample efficient than A3C. On six MuJoCo continuous control tasks it outperforms A3C and a truncated importance sampling baseline (Sections 4 and 6, Figures 1 and 3).
- Proposition 1: the operator defined by truncation with bias correction is a contraction with the discount factor as its modulus, and is equivalent to the Retrace operator (Section 7, Appendix C).

## Limits

The paper reports experiments and no convergence guarantee for ACER itself; Proposition 1 concerns the Retrace operator on a finite Markov decision process with finite state and action spaces (Appendix C). The experiments are on the 57 Atari games and six simulated continuous control tasks only.
