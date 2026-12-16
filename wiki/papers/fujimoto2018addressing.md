---
type: paper
title: "Addressing Function Approximation Error in Actor-Critic Methods"
authors: ["Scott Fujimoto", "Herke van Hoof", "David Meger"]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning, PMLR 80:1587-1596, 2018"
arxiv: "1802.09477"
summary: "Shows that overestimation of action values persists in actor-critic methods and introduces twin delayed DDPG (TD3), which takes the smaller of two critics' targets, delays the policy updates and smooths the target policy."
review: draft
---

## What it shows

- In an actor-critic method the update of the actor along the approximate critic raises the value estimate above the true value: for the deterministic policy gradient with normalized gradients, a small enough learning rate, and a value estimate that is at least the true value at the true policy, the value estimate of the updated policy is at least its true value, and the source plots the value estimate of DDPG above an estimate of the true value on Hopper-v1 and Walker2d-v1 (Section 4.1, Equations 4 to 7, Figure 1).
- A clipped double Q-learning target, the minimum of the two target critics' values of the action chosen by the current first actor, cannot, the source says, introduce any additional overestimation over the standard Q-learning target; the source updates both critics to the same target, since the actor is optimized with respect to the first critic (Section 4.2, Equation 10).
- Target networks reduce the accumulation of temporal-difference error, and the source delays the policy and target updates until the critic has been updated a fixed number of times, so that the actor is updated on a critic of lower variance (Section 5.2).
- Target policy smoothing adds Gaussian noise, clipped to an interval, to the action of the target actor in the critic's target, which fits the value of a neighbourhood of the target action and mimics the update of SARSA (Section 5.3, Equations 13 and 14).
- TD3 combines the three: a pair of critics updated to the minimum of their noisy target values, a single actor updated every few critic updates, and slowly tracked target networks. It matches or outperforms DDPG, PPO, TRPO, ACKTR and SAC in final performance and learning speed on seven MuJoCo tasks over 1 million time steps and 10 seeds (Section 6, Algorithm 1, Table 1).
- In the ablation, the full algorithm outperforms every other combination in most tasks, and adding only one component gives insignificant improvement in most cases (Section 6.2, Table 2).

## Limits

- The convergence result is for tabular clipped double Q-learning in a finite MDP, with every state-action pair and both value estimates updated infinitely often and learning rates that satisfy the Robbins–Monro conditions (Appendix A, Theorem 1); it does not cover TD3 with neural networks.
- The experiments are on seven MuJoCo tasks from OpenAI Gym, with one network size, one set of hyperparameters and 10 seeds; the source reports no other domain (Section 6.1).
- The ablation shows that removing a component can help on a task: TD3 without clipped double Q-learning scores higher on HalfCheetah, and TD3 without delayed policy updates scores higher on HalfCheetah and Walker2d (Table 2).
