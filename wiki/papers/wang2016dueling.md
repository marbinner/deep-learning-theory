---
type: paper
title: "Dueling Network Architectures for Deep Reinforcement Learning"
authors: ["Ziyu Wang", "Tom Schaul", "Matteo Hessel", "Hado van Hasselt", "Marc Lanctot", "Nando de Freitas"]
year: 2016
venue: "ICML 2016"
arxiv: "1511.06581"
summary: "Introduces the dueling network, a Q-network with a shared feature module and two streams that estimate the state value and the action advantages, and measures it on a corridor policy-evaluation task and on 57 Atari games."
review: draft
---

## What it shows

- A dueling network is a single Q-network whose lower layers are shared and which then splits into two streams, one producing a scalar estimate of the state value and one producing an estimate of the advantage of each action; an aggregating layer combines them into one Q value per action (Section 3, Equations (7)–(9)).
- The direct sum of the two streams is unidentifiable, because a constant added to the value and subtracted from every advantage leaves Q unchanged; the paper forces the advantage of the chosen action to zero by subtracting the maximum advantage, or subtracts the mean advantage, which it uses in all its experiments (Section 3, Equations (8)–(9)).
- In a corridor policy-evaluation task with 5, 10 and 20 actions, the dueling network reaches a lower squared error than a single-stream network of the same kind, and the gap grows with the number of actions (Section 4.1, Figure 3).
- Trained with double Q-learning on the 57 games of the Arcade Learning Environment, the dueling network scores higher than a single-stream network of similar capacity on 75.4% of the games, and combining it with prioritized experience replay gives the best mean score under both of the paper's metrics and the best median score under the 30 no-ops metric, while under the Human Starts metric the dueling network without prioritization has the higher median (117.1% against 115.3%) (Section 4.2, Table 1).

## Limits

The paper reports experiments and no convergence guarantee, and it does not compare the two aggregating modules of Equations (8) and (9) in a controlled experiment: it says only that a softmax version of Equation (8) gave results similar to Equation (9), which all its experiments use. Its Atari gains are measured with the training procedure of double Q-learning, except that the learning rate is slightly lower than double Q-learning's, the combined gradient entering the last convolutional layer is rescaled by $1/\sqrt{2}$, and the gradients are clipped to norm at most 10, with the learning rate and the gradient-clipping norm re-tuned on nine games for the prioritized variant.
