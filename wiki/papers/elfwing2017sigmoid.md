---
type: paper
title: "Sigmoid-Weighted Linear Units for Neural Network Function Approximation in Reinforcement Learning"
authors: [Stefan Elfwing, Eiji Uchibe, Kenji Doya]
year: 2018
venue: "Neural Networks 107, 3–11"
arxiv: "1702.03118"
doi: 10.1016/j.neunet.2017.12.012
summary: Introduces the sigmoid-weighted linear unit, the sigmoid function multiplied by its input, and its derivative, and uses them in reinforcement-learning agents for Tetris and Atari.
review: draft
---

## What it shows

- Proposes the sigmoid-weighted linear unit (SiLU), whose activation for an input is the sigmoid function multiplied by that input, and its derivative function (dSiLU) (Section 2.2, Equations 9 and 10; [[SiLU]]).
- Observes that for inputs of large magnitude the SiLU is approximately the rectifier, and that unlike the rectifier, the sigmoid and the hyperbolic tangent it is not monotonically increasing, but has a global minimum of approximately $-0.28$ at an input of approximately $-1.28$ (Section 2.2).
- Reports that in stochastic SZ-Tetris a shallow network with SiLU hidden units averaged 214 points against 191 for a rectifier network, and that a deep network with SiLUs in the convolutional layers and dSiLUs in the fully-connected layer averaged 229 points, better than the previous state of the art of 220 (Section 3.1, Table 1).
- Reports that in 12 Atari 2600 games a deep Sarsa($\lambda$) agent with SiLU and dSiLU units improved the mean DQN-normalized best score from 127% for double DQN to 332%, and the median from 105% to 125% (Section 3.3, Table 2).

## Limits

The evaluation is a set of reinforcement-learning experiments on stochastic SZ-Tetris, 10$\times$10 Tetris and 12 Atari 2600 games chosen as the DQN games whose names begin with A or B. It gives no analysis of approximation or optimization for the activation beyond the shape of the function and its derivative, and it compares the SiLU only with the rectifier, the sigmoid and the dSiLU, not with the GELU or with supervised classification and translation benchmarks.