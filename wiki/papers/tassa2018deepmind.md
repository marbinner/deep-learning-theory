---
type: paper
title: "DeepMind Control Suite."
authors: ["Yuval Tassa", "Yotam Doron", "Alistair Muldal", "Tom Erez", "Yazhe Li", "Diego de Las Casas", "David Budden", "Abbas Abdolmaleki", "Josh Merel", "Andrew Lefrancq", "Timothy Lillicrap", "Martin Riedmiller"]
year: 2018
venue: "arXiv preprint"
arxiv: "1801.00690"
summary: "Introduces the DeepMind Control Suite, a set of continuous control tasks on the MuJoCo physics engine with a standardised action, observation and reward structure, and reports baselines for three algorithms."
review: draft
---

## What it shows

- **The suite.** The DeepMind Control Suite is a set of continuous control tasks with a standardised structure and interpretable rewards, written in Python and powered by the MuJoCo physics engine, intended as performance benchmarks for reinforcement learning agents (Abstract, Section 2). It is publicly available at `github.com/deepmind/dm_control` (Abstract).
- **The standard structure.** With the exception of the LQR domain, actions lie in the unit box, rewards lie in the unit interval, and some tasks have sparse rewards in $\{0,1\}$ (Section 2, "Reinforcement Learning"). Tasks have no terminal states or time limit and are therefore infinite-horizon, except the LQR domain, which terminates with discount 0 when the state is close to zero (Section 2). Observations are low-dimensional state features by default, and a pixel wrapper replaces or adds images from the provided cameras (Section 2 and Section 4, "The suite module").
- **The domains.** The paper describes the physical model of each domain with the dimensions of its state, action and observation spaces, among them Pendulum, Acrobot, Cart-pole, Ball in cup, Point-mass, Reacher, Finger, Hopper, Fish, Cheetah, Walker, Manipulator, Stacker, Swimmer, Humanoid, Humanoid_CMU and LQR (Section 3). Tasks used for benchmarking are in the `BENCHMARKING` tuple and the rest in `EXTRA` (Section 3).
- **The baselines.** It reports results for A3C, DDPG and D4PG on state features, and for a pixel-only variant of D4PG, with the same hyperparameters across all tasks (Section 6). For state features A3C and DDPG were run with 15 seeds per task and D4PG with 5, and for raw pixels with 5 seeds per task (Section 6).

## Limits

- The tasks are simulated in MuJoCo, a continuous-time physics engine (Section 2).
- The baselines are not presented as upper bounds: the authors say the hyperparameters were not tuned per task and that better performance may be possible with the same algorithms (Section 6).
- The paper describes the release of 2018. Tasks and interfaces added to the software afterwards are not part of what it states.

## Note on the title

The paper's title is "DeepMind Control Suite", with no terminal period. This note writes it with a terminal period only so that it is not identical, ignoring case, to the name of the catalogue entry [[DeepMind Control Suite]]; the citation check treats the two as the same title.
