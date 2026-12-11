---
type: paper
title: "Proximal Policy Optimization Algorithms"
authors: ["John Schulman", "Filip Wolski", "Prafulla Dhariwal", "Alec Radford", "Oleg Klimov"]
year: 2017
venue: "arXiv preprint"
arxiv: "1707.06347"
summary: "Introduces proximal policy optimization, which maximizes a clipped probability-ratio surrogate objective over several epochs of minibatch stochastic gradient ascent on each batch of sampled data."
review: draft
---

## What it shows

- A surrogate objective for policy optimization that clips the probability ratio between the new and old policies to an interval around one, takes the minimum of the clipped and unclipped terms, and so becomes a lower bound on the unclipped conservative-policy-iteration objective that no longer rewards moving the ratio outside the interval (Section 3, Eq. 7). The paper writes the ratio as `r_t(θ)` and the clipping width as `ϵ`, and uses 0.2 in its continuous-control experiments.
- An alternative that penalizes the KL divergence from the old policy with a coefficient adapted towards a target divergence, which the paper reports performs worse than clipping in its experiments (Section 4, Table 1).
- An actor-critic algorithm that, each iteration, has `N` parallel actors collect `T` timesteps, estimates the advantages, and then optimizes the surrogate with minibatch SGD or Adam for `K` epochs (Section 5, Algorithm 1).
- On seven MuJoCo tasks with one million timesteps each, clipping at 0.2 scores highest among the surrogate variants tried, and PPO outperforms TRPO, CEM, A2C and A2C with a trust region on almost all of the tasks (Sections 6.1 and 6.2, Table 1, Figure 3).
- On 49 Atari games, PPO wins 30 games by the average reward over all training, against 18 for ACER and 1 for A2C, and 19 games by the average reward over the last 100 episodes, against 28 for ACER and 1 for A2C (Section 6.4, Table 2).

## Limits

The paper states no convergence or monotonic-improvement theorem for the clipped objective: it argues that the objective is a pessimistic lower bound and that it agrees with the unclipped objective to first order around the old parameters, and reports experiments. The comparisons are on seven simulated robotics tasks, on three Roboschool humanoid tasks and on Atari, with the hyperparameters of Tables 3 to 5 and three random seeds per setting in the MuJoCo and Atari comparisons. The adaptive KL variant is reported as worse than clipping only in those experiments.