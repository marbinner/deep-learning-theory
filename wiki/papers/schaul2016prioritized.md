---
type: paper
title: "Prioritized Experience Replay."
authors: ["Tom Schaul", "John Quan", "Ioannis Antonoglou", "David Silver"]
year: 2016
venue: "ICLR 2016"
arxiv: "1511.05952"
summary: "Introduces prioritized experience replay, which samples transitions from a replay memory with a probability that rises with their temporal-difference error, corrects the bias by importance sampling, and improves Double DQN on Atari."
review: draft
---

## What it shows

- A framework for replaying stored transitions non-uniformly: transition $i$ is sampled with a probability $P(i)$ that is proportional to its priority raised to the power $\alpha$, where the priority is the magnitude of the transition's last-seen temporal-difference error $\delta_i$ plus a small constant (proportional variant) or the reciprocal of its rank by that error (rank-based variant), and $\alpha = 0$ recovers uniform sampling (Section 3.3, Equation 1).
- Prioritized sampling changes the distribution of the updates and so biases their solution; the paper corrects it with the importance-sampling weights $(N \cdot P(i))^{-\beta}$, normalized so that the largest is 1 and folded into the update as a factor on the temporal-difference error, with $\beta$ annealed linearly to 1 over training (Section 3.4, Algorithm 1).
- On the Blind Cliffwalk, where a random sequence of actions reaches the reward with a probability that falls exponentially in the number of states, replaying transitions in a good order gives an exponential speed-up over uniform replay, and both stochastic variants reduce the number of updates by orders of magnitude (Sections 3.1–3.3, Figures 1 and 2).
- Added to DQN, prioritized replay raises the median normalized score over 49 games from 48% to 106% and improves on 41 of them; added to Double DQN, the proportional variant raises the median over 57 games from 111% to 128% and the mean from 418% to 551%, and learning reaches the baseline's performance in about half the training time (Section 4, Table 1, Figures 3 and 4).
- In a preliminary experiment on a class-imbalanced variant of MNIST, prioritized sampling without knowledge of the imbalance beats uniform sampling without it and approaches the uniform baseline that is told the imbalance (Section 6, Figure 5).

> [!notation]
> - $P(i)$ — the probability that transition $i$ is sampled.
> - $\delta_i$ — the temporal-difference error of transition $i$ at its last replay.
> - $\alpha$ — the prioritization exponent: how far the sampling departs from uniform.
> - $\beta$ — the exponent of the importance-sampling correction, annealed to $1$ over training.
> - $N$ — the number of transitions in the replay memory.

## Limits

The paper reports experiments and no convergence guarantee: the TD error is only a proxy for expected learning progress, and the paper says it can be a poor estimate when rewards are noisy (Section 3.2). Its Atari comparison tunes the prioritization exponents on a subset of eight games and uses a single setting across all games (Section 4), and the two variants perform similarly in practice, which the paper suspects is due to the clipping of rewards and TD errors (Section 5). The supervised-learning experiment is described as preliminary, and most of the extensions of Section 6 are proposals; the paper says its experiments indicate that intermediate off-policy variants could be more useful.
