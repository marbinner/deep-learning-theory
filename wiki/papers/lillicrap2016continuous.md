---
type: paper
title: "Continuous control with deep reinforcement learning"
authors: ["Timothy P. Lillicrap", "Jonathan J. Hunt", "Alexander Pritzel", "Nicolas Heess", "Tom Erez", "Yuval Tassa", "David Silver", "Daan Wierstra"]
year: 2016
venue: "ICLR 2016"
arxiv: "1509.02971"
summary: "Introduces deep deterministic policy gradient (DDPG), an off-policy actor-critic algorithm that learns a deterministic policy and an action-value function with deep networks, a replay buffer and target networks in continuous action spaces."
review: draft
---

## What it shows

- An actor-critic, model-free algorithm for continuous action spaces, built on the deterministic policy gradient of Silver et al. (2014) and on two devices of DQN: a replay buffer and separate target networks (Sections 1 and 3).
- The critic is fitted to one-step targets computed with a slowly updated target critic and target actor, and the actor is updated along the deterministic policy gradient, the gradient of the critic's value with respect to its action multiplied by the gradient of the actor's action with respect to its parameters (Section 3, Equation 6, Algorithm 1).
- The target networks follow the learned ones with a soft update at a small rate, rather than by copying the weights (Section 3).
- Batch normalization is applied to the state input and to the layers of both networks before the action input in the low-dimensional tasks (Section 3).
- Exploration is added to the deterministic policy as noise from an Ornstein–Uhlenbeck process, so that learning stays off-policy (Section 3, Equation 7).
- With one algorithm, one network architecture and one set of hyperparameters, the method learns policies on more than 20 simulated physics tasks from low-dimensional observations, and for many of the tasks directly from pixels, and some runs exceed the score of an iLQG planner with access to the simulator's dynamics (Section 4, Table 1).
- The paper reports that both additions are necessary to perform well across all tasks, and that learning without a target network is very poor in many environments (Section 4, Figure 2).

## Limits

The paper proves no convergence result for DDPG with nonlinear function approximators; it says that convergence is no longer guaranteed and reports experiments instead (Section 3 and Section 6). It reports results over five replicas, and on Torcs some replicas failed to learn a sensible policy (Section 4). The action-value estimates are less accurate on the harder tasks, where the policies are still competent (Section 4, Figure 3).