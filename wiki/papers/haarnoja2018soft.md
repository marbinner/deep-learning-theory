---
type: paper
title: "Soft Actor-Critic: Off-Policy Maximum Entropy Deep Reinforcement Learning with a Stochastic Actor"
authors: ["Tuomas Haarnoja", "Aurick Zhou", "Pieter Abbeel", "Sergey Levine"]
year: 2018
venue: "International Conference on Machine Learning (ICML) 2018"
arxiv: "1801.01290"
summary: "Introduces soft actor-critic, an off-policy actor-critic deep reinforcement learning algorithm that maximizes expected reward plus the entropy of a stochastic policy, and proves soft policy iteration converges within a policy class."
review: draft
---

## What it shows

- A maximum entropy objective that augments the expected reward with the expected entropy of the policy, weighted by a temperature, and recovers the conventional objective as the temperature goes to zero (Section 3.2, Equation 1).
- Soft policy iteration, which alternates a soft policy evaluation step with a soft policy improvement step that projects the improved policy onto a policy class by minimizing its Kullback–Leibler divergence from the exponential of the action value (Section 4.1, Equations 2–4).
- Soft policy evaluation converges to the soft action value of a fixed policy (Lemma 1), soft policy improvement does not lower the action value (Lemma 2), and repeated application from any policy in the class converges to a policy that is optimal in it (Theorem 1), under the assumption that the action space is finite (Section 4.1).
- A practical deep algorithm for continuous actions with a state value network, two action-value networks trained independently and a stochastic policy reparameterized through a neural network; the minimum of the two action values is used in the value and policy updates, and the value network is fitted to a slowly moving target (Section 4.2, Algorithm 1).
- On continuous control benchmarks from OpenAI Gym and rllab, the algorithm performs comparably to DDPG, PPO and TD3 on the easier tasks and outperforms them on the harder ones, learns faster and with better asymptotic performance than soft Q-learning, and varies less across random seeds than a deterministic variant (Sections 5.1 and 5.2, Figures 1–3).

## Limits

The convergence result is for soft policy iteration in the tabular setting, with a finite action space, and no convergence guarantee is given for the deep algorithm, which approximates both the action value and the policy (Section 4.1). The experiments cover six continuous control tasks, each run with five random seeds, and the paper reports that the reward scale had to be tuned for each environment (Sections 5 and Appendix D).
