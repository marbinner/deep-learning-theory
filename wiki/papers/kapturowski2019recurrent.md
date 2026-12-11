---
type: paper
title: "Recurrent Experience Replay in Distributed Reinforcement Learning"
authors: ["Steven Kapturowski", "Georg Ostrovski", "John Quan", "Rémi Munos", "Will Dabney"]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
url: "https://openreview.net/forum?id=r1lyTjAqYX"
aliases: ["Kapturowski et al. 2019"]
summary: "Introduces R2D2, a distributed value-based agent that trains recurrent Q-networks from replayed sequences of experience, storing the recurrent state and burning in a prefix of each sequence."
review: draft
---

## What it shows

- Introduces R2D2, the Recurrent Replay Distributed DQN, which trains recurrent Q-networks from distributed prioritized replay of fixed-length sequences of experience, with a single network architecture and a fixed set of hyperparameters across benchmarks (Abstract, Section 2.3).
- Identifies two effects of replay on a recurrent network, representational drift and recurrent state staleness, and measures them by the discrepancy between the action values computed from the stored recurrent state and from the state the network reconstructs at training time (Section 3).
- Compares a zero start state, a stored recurrent state and a burn-in prefix on DMLab levels, and finds that the stored state reduces the Q-value discrepancy more than the zero start state and that the burn-in prefix improves performance; the agent uses both (Section 3 and Figure 1).
- Reports that R2D2 quadruples the previous state of the art on Atari-57 and matches it on DMLab-30, and is the first agent to exceed human-level performance in 52 of the 57 Atari games, with the same architecture and hyperparameters on both benchmarks (Abstract, Sections 4.1 and 4.2).
- On DMLab-30 it reports state-of-the-art performance with a value-based agent, and its adapted variant R2D2+, with asymmetric reward clipping, a 15-layer ResNet and a shorter target update period, matches deep IMPALA in sample efficiency and asymptotic performance and sets a new state of the art (Section 4.2 and Table 1).
- A feed-forward ablation without the LSTM performs much worse, and restricting the history available to the policy at evaluation time degrades performance as the history shrinks, which the paper reads as the agent using its memory (Section 5, Figures 4 and 5).

## Limits

The empirical evaluation is on Atari-57 and DMLab-30 only, with no theory of why the recurrent network helps or of the training strategies; the paper says that the role of RNN training beyond memory is not previously studied and offers it as a hypothesis (Section 6). The agents consume billions of simulated frames, the paper names sample efficiency as an open direction, and the hardest exploration games of Atari-57, Montezuma's Revenge and Pitfall, are not solved (Sections 4.1 and 6). Several reported scores come from figures and tables whose values this note does not restate.
