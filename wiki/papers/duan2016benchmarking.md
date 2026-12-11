---
type: paper
title: "Benchmarking Deep Reinforcement Learning for Continuous Control"
authors: ["Yan Duan", "Xi Chen", "Rein Houthooft", "John Schulman", "Pieter Abbeel"]
year: 2016
venue: "Proceedings of The 33rd International Conference on Machine Learning (ICML 2016), PMLR 48:1329–1338"
arxiv: "1604.06778"
url: https://proceedings.mlr.press/v48/duan16.html
summary: "Presents a benchmark suite of continuous-control tasks on the Box2D and MuJoCo simulators, with a category of locomotion tasks in MuJoCo, and compares eight batch and online reinforcement learning algorithms on it."
review: draft
---

## What it shows

- **The benchmark.** The paper presents a benchmark suite of continuous-control tasks in four categories: five basic tasks (cart-pole balancing and swing-up, mountain car, acrobot swing-up, double inverted pendulum balancing), locomotion tasks, fifteen partially observable variants of the basic tasks, and hierarchical tasks; the benchmark and reference implementations are released at `https://github.com/rllab/rllab` (Abstract, Section 3).
- **The simulators.** Basic tasks are implemented in Box2D and tasks with more complicated dynamics, such as locomotion, in MuJoCo (Section 3).
- **The locomotion tasks.** The category holds Swimmer, Hopper, Walker, Half-Cheetah, Ant, Simple Humanoid and Full Humanoid, all with the goal of moving forward as quickly as possible; the paper calls them "six locomotion tasks" but names seven, and Figure 1 illustrates seven (Section 3.2, Section 1.2 of the supplementary material, Figure 1). Each task's observation, reward and termination condition is specified in Section 1.2 of the supplementary material, with the observation dimensions ranging from 13 for Swimmer to 142 for Full Humanoid and 2 to 28 actuated joints.
- **The algorithms.** It implements the batch algorithms REINFORCE, TNPG, RWR, REPS, TRPO, CEM and CMA-ES, the online algorithm DDPG, and recurrent variants of the batch algorithms, and evaluates them over five random seeds, with the hyperparameters of all algorithms except DDPG chosen by a grid search on two tasks of each category (DDPG uses those of Lillicrap et al., 2015), the better of the two best choices of the category being reported on the other tasks (Sections 4 and 5).
- **The findings.** Among the algorithms implemented, TNPG, TRPO and DDPG are the effective methods for training deep neural network policies, and all of them perform poorly on the hierarchical tasks (Section 6, Section 8).

## Limits

- The paper specifies the tasks at the level of observations, actions and rewards and leaves the physics parameters to the source code (Section 1 of the supplementary material).
- The reported numbers are averages over five seeds, with hyperparameters tuned on two tasks of each category and, on the other tasks, the better of the two best settings of the category reported, so the numbers for those other tasks are not tuned per task (Section 5).
- The benchmark is simulated only, which the paper chooses to reduce computation time and to make experiments reproducible (Section 7).