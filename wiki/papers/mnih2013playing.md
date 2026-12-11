---
type: paper
title: "Playing Atari with Deep Reinforcement Learning"
authors: ["Volodymyr Mnih", "Koray Kavukcuoglu", "David Silver", "Alex Graves", "Ioannis Antonoglou", "Daan Wierstra", "Martin Riedmiller"]
year: 2013
venue: "NIPS Deep Learning Workshop 2013"
arxiv: "1312.5602"
summary: "Introduces the deep Q-network: a convolutional network trained by Q-learning on minibatches of transitions drawn from a replay memory, which learns seven Atari 2600 games from pixels alone and beats previous methods on six."
review: draft
---

## What it shows

- A single architecture and one set of hyperparameters, applied to seven Atari 2600 games from raw pixels, beats the previous methods on six of them and surpasses an expert human player on three (Abstract, Section 5.3, Table 1).
- The network is trained by a variant of Q-learning on minibatches of experience drawn at random from a replay memory, which removes the correlations between consecutive samples and smooths the training distribution (Sections 1 and 4).
- The Q-network takes the last four preprocessed frames as input and has one output unit per action, so all action values of a state come from a single forward pass; the network is two convolutional layers of 16 filters of $8 \times 8$ with stride 4 and 32 filters of $4 \times 4$ with stride 2, a fully connected layer of 256 rectified units, and a linear output layer (Section 4.1).
- The loss of Section 2 computes its target with the parameters of the previous iteration held fixed, and the algorithm is model-free and off-policy (Section 2); Algorithm 1 instead writes the target with the current parameters — the reward alone for a terminal transition, and the reward plus the discounted largest action value of the next state, read from the same network, for a non-terminal one (Algorithm 1).
- The paper also reports that the method did not diverge in any of its experiments, and that the average predicted action-value rises more smoothly during training than the average reward (Section 5.1).

## Limits

The paper reports experiments and no convergence guarantee: it cites the divergence of Q-learning with a nonlinear function approximator (Section 3) and reports that no divergence occurred in its own runs, "despite lacking any theoretical convergence guarantees" (Section 5.1). The seven games are Atari games from the Arcade Learning Environment; the same architecture and hyperparameter settings are used on all seven, except the frame-skip count for Space Invaders, which is 3 instead of 4 (Section 5). The comparison is with Sarsa, Contingency and HNeat (Section 5.3, Table 1).