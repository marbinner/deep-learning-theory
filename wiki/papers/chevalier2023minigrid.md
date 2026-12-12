---
type: paper
title: "Minigrid & Miniworld: Modular & Customizable Reinforcement Learning Environments for Goal-Oriented Tasks"
authors: [Maxime Chevalier-Boisvert, Bolun Dai, Mark Towers, Rodrigo de Lazcano, Lucas Willems, Salem Lahlou, Suman Pal, Pablo Samuel Castro, Jordan Terry]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023), Datasets and Benchmarks Track, pages 73383-73394"
arxiv: "2306.13831"
summary: "Describes the Minigrid and Miniworld libraries of goal-oriented 2D and 3D reinforcement learning environments, their design, their environment and world generation API, and case studies of transfer learning between their observation spaces."
review: draft
---

## What it shows

- The two libraries hold goal-oriented, navigation-based and instruction-based environments and were created with a minimalistic design so that users can create new environments with a small set of functions; Minigrid is a 2D GridWorld backend in NumPy and Miniworld a 3D library built on Pyglet, and both follow the Gym, now Gymnasium, environment interface (Sections 1, 2.1 and 2.2).
- Each Minigrid environment is a two-dimensional grid of tiles, each empty or occupied by an object such as a wall, a key or a goal, and by default its transition function is deterministic (Section 2.2).
- By default an agent observes a dictionary of three items: an image, which is a top-down render of its view that can be limited to a fixed distance or cover the whole environment, an integer for the direction it faces, and a text mission that says what to do and can change when the environment resets (Section 2.2).
- The action space is discrete and the same in every environment, with seven actions: turn left, turn right, move forward, pick up, drop, toggle and done; an action can have no effect in a state where it does not apply (Section 2.2).
- The default reward is sparse, non-zero only when the mission is accomplished, and can be changed by overwriting the environment's reward function (Section 2.2).
- The environments are partially observable Markov decision processes (Section 2), and the paper reports case studies of transfer learning between Minigrid and Miniworld for a PPO agent and for ten human subjects (Sections 3.1 and 3.2).

## Limits

- The paper describes the libraries and their API and reports case studies; it states no theorem and gives no benchmark score of an algorithm across a fixed set of environments.
- The training of the RL-agent case study uses the default Stable-Baselines3 PPO hyperparameters (Appendix E); its policy architecture is described in Section 3.1 and includes a custom feature extractor (Section 3.3), and the paper does not compare algorithms.
- Miniworld, the 3D counterpart, is described in the same paper but is not part of the Minigrid library; this note is about Minigrid alone.
