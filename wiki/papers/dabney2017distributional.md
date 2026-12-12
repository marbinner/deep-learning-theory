---
type: paper
title: "Distributional Reinforcement Learning with Quantile Regression"
authors: ["Will Dabney", "Mark Rowland", "Marc G. Bellemare", "Rémi Munos"]
year: 2018
venue: "Proceedings of the AAAI Conference on Artificial Intelligence (AAAI 2018), Vol. 32"
arxiv: "1710.10044"
doi: 10.1609/aaai.v32i1.11791
summary: "Learns the value distribution end-to-end under the Wasserstein metric by quantile regression, and the QR-DQN algorithm that outperforms C51 on Atari 2600."
review: draft
---

## What it shows

- **Quantile regression for the value distribution.** Whereas C51 uses fixed locations for its approximation distribution and adjusts their probabilities, the paper assigns fixed, uniform probabilities to adjustable locations and uses quantile regression to stochastically adjust those locations so as to minimize the Wasserstein distance to a target distribution (Introduction).
- **Theory.** The contraction result of Bellemare, Dabney and Munos (2017) for the distributional Bellman operator is extended to the approximate distribution setting, and the paper formally proves contraction mapping results for its overall algorithm (Introduction), the main result being that the combination of the projection implied by quantile regression with the Bellman operator is a contraction in the maximal form of the $\infty$-Wasserstein metric, for MDPs with countable state and action spaces (Proposition 2, "Combining Projection and Bellman Update"); the paper concludes that it performs distributional reinforcement learning end-to-end under the Wasserstein metric (Introduction).
- **The algorithm.** QR-DQN: the Q-learning analogue built on the DQN architecture with a quantile Huber loss and Adam in place of RMSProp, plus QR-TD for policy evaluation (Sections on the algorithms). Unlike C51 it needs no projection onto the approximating distribution's support and no hyper-parameter giving the bounds of that support.
- **Empirical results on Atari 2600.** On the 57 Atari 2600 games of the Arcade Learning Environment, QR-DQN outperforms many of the recent improvements on DQN, including the related distributional algorithm C51, in mean and median human-normalized score (Table 1, "Best agent performance"), and the Huber quantile regression version gains a median score increment over C51 (Introduction).

## Limits

- The Wasserstein metric viewed as a loss cannot in general be minimized using stochastic gradient methods (the negative result of Bellemare, Dabney and Munos 2017, further developed in the paper); quantile regression is the way around the biased sample gradients, and it minimizes the Wasserstein loss.
- The empirical comparison is between the pure versions of C51 and QR-DQN, without the dueling architecture or prioritized replay (Section "Evaluation on Atari 2600").
- The paper was published at AAAI 2018 (Proceedings of the AAAI Conference on Artificial Intelligence, Vol. 32, DOI 10.1609/aaai.v32i1.11791); its arXiv posting of 2017 carries no venue.
