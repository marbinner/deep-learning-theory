---
type: paper
title: "BabyAI: A Platform to Study the Sample Efficiency of Grounded Language Learning"
authors: ["Maxime Chevalier-Boisvert", "Dzmitry Bahdanau", "Salem Lahlou", "Lucas Willems", "Chitwan Saharia", "Thien Huu Nguyen", "Yoshua Bengio"]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1810.08272"
summary: "Introduces BabyAI, a platform for grounded language learning: a partially observable 2D gridworld with 19 levels, instructions from a synthetic language given by a context-free grammar, a simulated human teacher, and learning baselines."
review: draft
---

## What it shows

- **The platform.** BabyAI is a research platform for grounded language learning with a simulated human in the loop: an efficiently simulated 2D gridworld environment, MiniGrid, a partially observable environment populated with entities of different colors (the agent, balls, boxes, doors, keys) that the agent can pick up, drop and move, and unlock doors with keys matching their color (Section 3.1). At each step the agent receives a $7 \times 7$ representation of its field of view and a Baby Language instruction as a textual string (Section 3.1).
- **The Baby Language.** A synthetic language, a proper subset of English, defined by a context-free grammar (Backus–Naur Form, Figure 2) with $2.48 \times 10^{19}$ possible instructions: the agent can be told to go to objects, pick up objects, open doors and put objects next to other objects, and the language expresses conjunctions and sequences of such tasks (Section 3.2). A verifier checks whether a sequence of actions achieves the goal of an instruction (Section 3.2).
- **The levels.** 19 levels of increasing difficulty, each a distribution of missions (an instruction within an initial environment state), built from 13 named competencies (ROOM, DISTR-BOX, DISTR, MAZE, UNBLOCK, UNLOCK, IMP-UNLOCK, GOTO, OPEN, PICKUP, PUT, LOC, SEQ), culminating in the BossLevel which requires all of them (Section 3.3 and Table 1).
- **The bot.** A hand-crafted bot agent that simulates a human teacher: it has direct access to a tree representation of instructions, executes a stack machine of subgoals (Open, Close, Pickup, Drop, GoNextTo, Explore), tracks the cells it has seen, and can generate demonstrations or suggest actions for any level (Section 3.4).
- **Baseline results and sample efficiency.** Imitation learning from bot demonstrations on one million demonstrations per level solves every single-room level with a success rate of $100.0\%$ and reaches $77\%$ on the BossLevel (Section 4.2, Table 2). The paper estimates, with a Gaussian-process interpolation over dataset sizes, the number of demonstrations or episodes needed to reach a $99\%$ success rate on six levels: for imitation learning from 8.431–12.43 thousand demonstrations on GoToRedBallGrey to 341.1–408.5 thousand on GoTo, and for reinforcement learning from 15.9–17.4 thousand episodes on GoToRedBallGrey to 816–1964 thousand on GoTo, with the sample efficiency of RL anywhere between 2 and 10 times worse than that of IL (Section 4.2, Table 3). In five combinations of base levels and a target level, pretraining with GoToLocal among the base levels reduces the demonstrations required to solve the target level in four of them (Section 4.3, Table 4), and interactive imitation learning cuts the demonstrations by up to a factor of four (Section 4.4, Table 5).

## Limits

- The RL and IL baselines are PPO and behavioral cloning with a GRU/CNN/FiLM/LSTM model; the paper's conclusion is that current methods are not sample-efficient enough for learning a compositional language, and that an improvement of at least three orders of magnitude is needed for human-in-the-loop training to become realistic (Section 5).
- The sample-efficiency numbers for imitation learning are estimates from a Gaussian-process posterior over a grid of dataset sizes, not direct measurements (Section 4.2 and Appendix A.2); the RL numbers are 99% confidence intervals over ten repetitions (Appendix A.1).
- The environments are built on MiniGrid, whose details (world, reward, action space, observation space) the paper leaves to Appendix B; the entry for the [[BabyAI]] environment records what that appendix states.
