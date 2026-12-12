---
type: paper
title: "OpenAI Gym."
authors: ["Greg Brockman", "Vicki Cheung", "Ludwig Pettersson", "Jonas Schneider", "John Schulman", "Jie Tang", "Wojciech Zaremba"]
year: 2016
venue: "arXiv preprint"
arxiv: "1606.01540"
summary: "Introduces OpenAI Gym, a toolkit for reinforcement learning research: a growing collection of environments under one interface, with strict versioning of every environment, a Monitor that records runs, and a website of scoreboards."
review: draft
---

## What it shows

- **The toolkit.** OpenAI Gym is a software package that combines a collection of reinforcement learning tasks, called environments, under a common interface, with a website where users post results and compare algorithms. The environments are versioned so that a change to one always raises its version number, as Cartpole-v0 becomes Cartpole-v1, which makes results before and after a change distinguishable, so that results remain meaningful and reproducible (Abstract, Sections 1 and 3).
- **The interface.** The paper abstracts the environment and not the agent, so that a user may write an agent that updates online or one that updates in batches. It shows a single episode of 100 timesteps: `env.reset()` samples an initial state and returns the first observation, and `env.step(a)` returns the next observation, the reward and a boolean flag that says whether the episode has ended, together with an info object (Section 2).
- **The episodic setting.** Gym focuses on episodic reinforcement learning: the initial state of each episode is sampled from a distribution, the interaction proceeds until a terminal state, and the goal is to maximize the expectation of total reward per episode in as few episodes as possible. The environment is formalized as a partially observable Markov decision process (Section 2).
- **Design decisions.** The paper emphasizes sample complexity as well as final performance, asks users for a Writeup with their parameters and a link to code so that results can be reproduced, and by default instruments environments with a Monitor whose behaviour is configurable, which records each step and reset, can record video periodically and is enough to produce learning curves (Section 3).
- **The environments.** At the initial beta release the collection held classic control and toy text tasks, algorithmic tasks such as adding multi-digit numbers and reversing sequences, Atari games with screen images or RAM as input through the Arcade Learning Environment, Go on 9x9 and 19x19 boards against the Pachi engine, and 2D and 3D robot control tasks in the MuJoCo physics engine, some adapted from RLLab. Later environments were built on Box2D and on the Doom game engine through VizDoom (Section 4, Figure 1).
- **Future directions.** The paper lists a multi-agent setting, curriculum and transfer learning, and operation on real robots as extensions it hopes to make, so the collection of the paper contains no multi-agent tasks (Section 5).
- **Limits.** It is a whitepaper about the software: it gives no action space, observation or reward structure for any family of environments beyond the Atari input, and reports no benchmark of a learning algorithm.
