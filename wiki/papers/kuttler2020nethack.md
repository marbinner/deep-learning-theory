---
type: paper
title: "The NetHack Learning Environment"
authors: ["Heinrich Küttler", "Nantas Nardelli", "Alexander H. Miller", "Roberta Raileanu", "Marco Selvatici", "Edward Grefenstette", "Tim Rocktäschel"]
year: 2020
venue: "Advances in Neural Information Processing Systems 33 (NeurIPS 2020)"
arxiv: "2006.13760"
summary: "Presents the NetHack Learning Environment, a Gym interface around the game NetHack with a symbolic observation space and a suite of tasks, with baselines trained by IMPALA and Random Network Distillation."
review: draft
---

## What it shows

- **The environment.** The NetHack Learning Environment (NLE) wraps NetHack 3.6.6, the 36th public release of the game, in a turn-based Gym interface that leaves the game's dynamics unchanged and adds control over the random number generator and access to the game's internal state (Section 2.2). By default an observation holds the symbolic dungeon map as glyph, character, colour and special tensors of shape $21 \times 79$, a vector of 25 bottom-line statistics, the current message, and padded inventory arrays (Section 2.2 and Appendix B). The environment has 93 actions, 77 commands and 16 movement actions (Section 2.2); Appendix C instead says it pre-defines 98 actions, 16 compass directions and 82 commands, and the paper does not reconcile the two counts.
- **A task suite.** The paper releases tasks with different reward functions and action spaces: reaching the staircase down, reaching it while keeping the pet adjacent, eating, collecting gold, maximising the in-game score, scouting unseen tiles and finding the Oracle (Section 2.3 and Appendix E). All but the gold task disable autopickup, all tasks penalise an action that does not advance the game timer by $0.001$, and bones files are disabled (Appendix E).
- **An evaluation protocol.** An episode of the full game is solved when the agent retrieves the Amulet of Yendor and offers it on the Astral Plane, and the environment is declared solved once agents ascend in ten consecutive episodes on unseen seeds with a random character (Section 2.4). Until then the paper recommends comparing models on the in-game score over 1000 episodes of unseen seeds (Section 2.4).
- **Baselines.** The paper trains an IMPALA agent with a convolutional and LSTM policy on 1B environment steps, with the seed changed after every episode and four character configurations, and reports gains from Random Network Distillation on several tasks (Section 2.5 and Section 3). Test performance rises monotonically with the number of training seeds, and the gap between training and test performance becomes narrow at 1000 seeds (Section 3.1).

## Limits

- The baselines reach only the early stages of the game: the agents learn the staircase, pet and eat tasks in part, collect some gold, and none finds the Oracle except one episode (Section 3). The paper presents these as baselines and not as a solution.
- The task suite is the paper's initial suite, released as "a set of initial tasks for tractable subgoals in the game" (Section 2.3).
- The action counts of Section 2.2 and Appendix C disagree, and the entry for the environment does not choose between them.
