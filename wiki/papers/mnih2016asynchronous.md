---
type: paper
title: "Asynchronous Methods for Deep Reinforcement Learning"
authors: ["Volodymyr Mnih", "Adrià Puigdomènech Badia", "Mehdi Mirza", "Alex Graves", "Timothy P. Lillicrap", "Tim Harley", "David Silver", "Koray Kavukcuoglu"]
year: 2016
venue: "ICML 2016"
arxiv: "1602.01783"
summary: "Introduces asynchronous actor-learners on multiple CPU threads as a way to train deep reinforcement learning agents without experience replay, including asynchronous advantage actor-critic (A3C)."
review: draft
---

## What it shows

- Asynchronous variants of one-step Sarsa, one-step Q-learning, `n`-step Q-learning and advantage actor-critic, in which several actor-learners run on the threads of one machine and update a shared model without locks and without an experience replay memory (Section 4).
- [[Asynchronous advantage actor-critic]] (A3C) keeps a policy and an estimate of the value function, and updates both from the same `n`-step returns, with the value estimate as the baseline of the policy gradient (Section 4, Algorithm S3).
- A3C, LSTM reaches a higher mean human-normalized score than DQN, Gorila, double DQN, [[Dueling network|dueling double DQN]] and prioritized DQN on 57 Atari 2600 games, training for four days on 16 CPU cores and no GPU (623.0% against 463.6%; Section 5.1, Table 1). The feedforward agent reaches 496.8% after four days, and after one day it matches the average score of dueling double DQN (Section 5.1).
- A3C also learns continuous-action control tasks in MuJoCo and a strategy for exploring randomly generated 3D mazes from images (Sections 5.3 and 5.4).

## Limits

The paper states no convergence guarantee for its algorithms; its results are experiments (Sections 5.1 to 5.4). Its Atari comparison largely follows the training and evaluation protocol of double DQN, with hyperparameters tuned on six games and then fixed for all 57, and the scores of Table 1 come from the final network weights of the runs.
