---
type: paper
title: "Deep Reinforcement Learning with Double Q-learning"
authors: [Hado van Hasselt, Arthur Guez, David Silver]
year: 2016
venue: "Proceedings of the AAAI Conference on Artificial Intelligence, 30(1)"
arxiv: "1509.06461"
doi: 10.1609/aaai.v30i1.10295
summary: Shows that Q-learning with a deep network overestimates action values on Atari games and proposes Double DQN, which selects the action with the online network and evaluates it with the target network.
review: draft
---

## What it shows

- Even with a deep neural network and deterministic environments, Q-learning and its DQN instantiation can substantially overestimate action values. Overestimations are observed for DQN in all 49 tested Atari games.
- Theorem 1 considers a state in which all the true optimal action values are equal, and a set of action-value estimates that are on the whole unbiased, are not all correct, and have positive mean squared error, with at least two actions. It gives a lower bound on the overestimation of their maximum: the maximum exceeds the true value by at least the square root of the mean squared error divided by one less than the number of actions, while the lower bound on the absolute error of the Double Q-learning estimate is zero.
- Double DQN replaces the DQN target, which takes the maximum of the target network's action values, with the value that the target network assigns to the action that the online network selects.
- On 49 Atari games Double DQN raises the median normalized score from 93.5% to 114.7% and the mean from 241.1% to 330.3%, with the same hyper-parameters as DQN; with human starts the median rises from 47.5% to 88.4% and the mean from 122.0% to 273.1%.

## Limits

- The empirical evaluation is on Atari 2600 games only, with the network and hyper-parameters of Mnih et al. (2015); the tuned Double DQN changes two hyper-parameters (the target-network copy interval and the exploration rate) and uses a single shared bias in the top layer of the network.
- The theorem concerns the overestimation of a single state's action-value estimates; it does not show that reducing overestimation always improves a policy, and the paper notes that overoptimism need not harm policy quality, as in Pong.