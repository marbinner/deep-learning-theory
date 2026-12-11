---
type: paper
title: "A Distributional Perspective on Reinforcement Learning"
authors: ["Marc G. Bellemare", "Will Dabney", "Rémi Munos"]
year: 2017
venue: "Proceedings of the 34th International Conference on Machine Learning (ICML 2017), PMLR 70:449-458"
arxiv: "1707.06887"
summary: "Argues that a reinforcement learning agent should model the distribution of the random return, not only its mean, and gives the distributional Bellman operators, the categorical algorithm and Atari results."
review: draft
---

## What it shows

- **The distributional Bellman operators.** The paper removes the expectations from Bellman's equations and studies the value distribution, the distribution of the random return (Sections 1, 3). For policy evaluation the distributional Bellman operator is a contraction with modulus the discount factor in the maximal Wasserstein metric (Lemma 3), while it is not a contraction in total variation, Kullback–Leibler divergence or Kolmogorov distance. In the control setting the distributional Bellman optimality operator is not a contraction in any metric over distributions (Proposition 1), may have no fixed point (Proposition 2), and a fixed point does not guarantee convergence (Proposition 3); the best convergence result is pointwise convergence to the nonstationary optimal value distributions (Theorem 1).
- **The categorical algorithm.** An approximation of the value distribution by a discrete distribution over fixed atoms, trained by projecting each sample Bellman update onto the atoms and minimizing the cross-entropy (Section 4.2); inside a DQN agent it is called Categorical DQN, and the 51-atom version C51 (Section 5). A one-parameter alternative, the Bernoulli algorithm, is also given.
- **Empirical results on Atari 2600.** On the Arcade Learning Environment, C51 outperforms DQN, Double DQN, the Dueling architecture and Prioritized Replay on the 57-game suite, comparing the best evaluation score achieved during training (Section 5.2, Figures 6 and 7), with mean and median normalized scores of 701% and 178% of the human baseline, and surpasses the current state of the art by a large margin in a number of games, most notably Seaquest (the mean was corrected from an initial 1010% by the erratum). More atoms in the value distribution always improved performance in the experiments (Section 5.1).

## Limits

- The contraction result is for the policy evaluation operator and the maximal Wasserstein metric of the source; the paper states that the same operator is not a contraction in total variation distance (citing Chung & Sobel, 1987), and that similar results can be derived for the Kullback–Leibler divergence and the Kolmogorov distance, so the choice of metric is part of the result.
- The algorithmic part is an approximation scheme: the projected Bellman update reduces distributional regression to multiclass classification, and the paper notes that the Wasserstein loss is not available from sample transitions (Section 4.2).
- The empirical claims are measurements on the Arcade Learning Environment with the DQN architecture, on five training games for tuning and 52 for testing; action selection still maximizes the expected value under an epsilon-greedy policy, which the paper leaves as future work (Section 5).
- The paper's mean score across games was initially reported as 1010% and corrected to 701% in an erratum, because evaluation episodes in one game (Atlantis) lasted over 30 minutes, where the other results cap episodes at 30 minutes.
