---
type: paper
title: "Conservative Q-Learning for Offline Reinforcement Learning"
authors: ["Aviral Kumar", "Aurick Zhou", "George Tucker", "Sergey Levine"]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.04779"
summary: "Introduces conservative Q-learning (CQL), an offline reinforcement learning algorithm that penalizes the action values of the actions a dataset does not contain, so that the value of a policy under them is a lower bound on its true value."
review: draft
---

## What it shows

- Conservative Q-learning (CQL), a family of objectives for training the action values of an offline reinforcement learning agent from a fixed dataset: the standard Bellman error, plus a term that lowers the expected action value under a distribution over actions at the states of the dataset and raises it under the behavior policy of the dataset, with the strength of the penalty a tradeoff factor (Sections 3.1 and 3.2, Equations 1 to 4).
- Two instances of that family: the variant whose regularizer is the entropy of the action distribution and whose penalty is a soft-maximum of the action values, and the variant whose regularizer is a KL divergence to a prior over actions; Appendix A derives both and adds a variance-penalizing variant from distributionally robust optimization (Section 3.2).
- With a penalty strength large enough, the action values of the update of Equation 1 lower-bound the true action values of the policy at every state and action of the dataset, and those of Equation 2, when its action distribution is the policy, lower-bound the value of the policy, a tighter bound (Theorems 3.1 and 3.2, without function approximation; Theorems D.1 and D.2 extend the result of Equation 2 to linear function approximation and to neural-network function approximation under the neural tangent kernel).
- CQL expands the gap between the expected action values under the behavior policy and under the action distribution its own update maximizes over, for a penalty strength large enough (Theorem 3.4), and it optimizes the return of the empirical Markov decision process minus a penalty term (Theorems 3.5 and 3.6), which gives a safe policy improvement over the behavior policy.
- On the [[D4RL]] benchmarks CQL outperforms the prior offline methods by as much as 2 to 3 times on the datasets that combine several policies and by as much as 2 to 5 times on many benchmark tasks, is the only method that beats behavioral cloning on the Adroit tasks that use human demonstrations and on the Franka Kitchen tasks, and is the only method that attains a non-zero return on the harder AntMaze tasks (Section 6, Tables 1 to 3).
- On five discrete-action Atari games trained on 1% and 10% of the samples of an online DQN replay dataset, CQL outperforms REM and QR-DQN, by 36 times on Q*bert and 6 times on Breakout with 1% of the data (Section 6, Table 3).
- Of the three quantities compared in Table 4 on three D4RL datasets, CQL is the only one whose predicted policy value stays below the true return of the policy, so the lower bound it learns is the one that is measured, and the entropy variant of the penalty is much less conservative than the pointwise one of Equation 1.

## Limits

- The lower-bound theorems are proved for the exact, tabular setting of Equations 1 and 2, and are extended to linear function approximation and to a neural-network function approximation under the neural tangent kernel; the authors leave the analysis of CQL with deep networks to future work (Section 3.1 and Section 7).
- Theorems 3.1 and 3.2 hold with a failure probability and need a penalty strength above a bound that involves the sampling error of the dataset; with the exact Bellman operator any positive strength suffices. The theorems of Section 3.3 are stated without the finite-sample error, and Theorem 3.6 holds with high probability.
- The safe improvement bound of Theorem 3.6 is a bound on the performance of the policy in the true Markov decision process against the behavior policy there, and its second term is the gain of the policy in the empirical process, so the improvement it promises is over the behavior policy and not over the best policy.
- Every experiment is offline: offline RL algorithms, the paper says, learn from large, previously collected datasets, without interaction, and the agent in every experiment of Section 6 takes no further action in the environment. The returns of the D4RL tasks are the normalized, smooth average undiscounted return over 4 seeds; the Atari games are evaluated on datasets of 1% and 10% of an online DQN replay dataset, following Agarwal et al., with returns reported after 5X gradient steps of training (Section 6, Appendix F).
- The paper is a preprint on arXiv; the venue above is the record of its appearance in the proceedings of NeurIPS 2020, taken from the proceedings page.
