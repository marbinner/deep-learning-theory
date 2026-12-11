---
type: paper
title: "Implicit Quantile Networks for Distributional Reinforcement Learning"
authors: ["Will Dabney", "Georg Ostrovski", "David Silver", "Rémi Munos"]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning (ICML 2018), PMLR 80:1096-1105"
arxiv: "1806.06923"
summary: "Learns the full quantile function of the state-action return distribution, giving the implicitly defined return distributions of implicit quantile networks (IQN) and improved performance on 57 Atari 2600 games."
review: draft
---

## What it shows

- **The full quantile function.** The paper extends QR-DQN ([[dabney2017distributional]]) from learning a discrete set of quantiles to learning the full quantile function, a continuous map from probabilities to returns; combined with a base distribution this forms an implicit distribution capable of approximating any distribution over returns given sufficient network capacity (Section 1).
- **Benefits over QR-DQN.** The approximation error is no longer controlled by the number of quantiles output by the network but by the size of the network and the amount of training; IQN can be used with as few or as many samples per update as desired; and a non-uniform base distribution expands the class of policies to epsilon-greedy policies on arbitrary distortion risk measures (Section 1).
- **Empirical results on Atari 2600.** On the 57 Atari 2600 games in the Arcade Learning Environment, IQN significantly outperforms QR-DQN and nearly matches the performance of [[Rainbow]], which combines many orthogonal advances; in human-starts and in the hardest Atari games IQN improves over Rainbow (Section 1).

## Limits

- The implicit distribution is capable of approximating any distribution over returns only "given sufficient network capacity" (Section 1).
- The empirical claims are measurements on the Atari-57 benchmark of the Arcade Learning Environment, against Rainbow, which combines many orthogonal advances that IQN forgoes (Section 1).
