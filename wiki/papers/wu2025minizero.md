---
type: paper
title: "MiniZero: Comparative Analysis of AlphaZero and MuZero on Go, Othello, and Atari Games"
authors: [Ti-Rong Wu, Hung Guei, Pei-Chiun Peng, Po-Wei Huang, Ting Han Wei, Chung-Chin Shih, Yun-Jui Tsai]
year: 2025
venue: "IEEE Transactions on Games"
arxiv: "2310.11305"
doi: 10.1109/TG.2024.3394900
summary: Introduces the MiniZero framework and compares AlphaZero, MuZero, Gumbel AlphaZero and Gumbel MuZero on 9x9 Go, 8x8 Othello and 57 Atari games, with a section that describes the Gumbel Zero algorithms.
review: draft
---

## What it shows

- Introduces MiniZero, a zero-knowledge learning framework that supports AlphaZero, MuZero, Gumbel AlphaZero and Gumbel MuZero, and compares the four algorithms on two board games, 9x9 Go and 8x8 Othello, and 57 Atari games (Abstract, Sections I and IV-A).
- Describes the Gumbel Zero algorithms, Gumbel AlphaZero and Gumbel MuZero, as incorporating Gumbel noise into AlphaZero and MuZero to guarantee policy improvement, with modifications to the action selection at the root of the Monte Carlo tree search, the selection of the action in the environment, and the update of the policy network (Section II-C).
- Describes the root action selection with the Gumbel-Top-k trick and Sequential Halving: it samples the top actions by the sum of a sampled Gumbel variable and the logit of the policy network, runs Sequential Halving when the simulation budget is larger than the number of sampled actions, and plays the action with the highest sum of the Gumbel variable, the logit and a monotonically increasing transformation of the action value (Section II-C).
- Describes the policy-network update of the Gumbel algorithms: the training target uses the sampled action value for each visited action and the value network for each action that was not visited (Section II-C).
- The Gumbel Zero algorithms were introduced by [[danihelka2022policy]]. MiniZero reports that they match AlphaZero and MuZero for both board games and Atari games, and that they still perform with as few as two simulations (Section I); it adds that the matching holds when training with the same number of simulations (Section IV-A). In its own experiments, however, Gumbel MuZero at two simulations is the weakest of the six board-game models on 9x9 Go, and on Atari Gumbel MuZero at two simulations is generally weaker than at 18 simulations and than MuZero at 50 simulations, though it performs best in 13 of the 57 games and beats MuZero at 50 simulations on gravitar, phoenix and video_pinball (Sections IV-B and IV-D).
