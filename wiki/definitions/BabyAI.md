---
type: definition
kind: object
family: environment
aliases: [BabyAI platform]
summary: "A platform for grounded language learning: a partially observable 2D gridworld with 19 levels, instructions from a synthetic language defined by a grammar, seven discrete actions and sparse rewards."
axis: data
source: "[[chevalier2019babyai]]"
locator: "Section 3 and Appendix B"
action-space: discrete
observation: mixed
multi-agent: false
reward: sparse
review: draft
---

**BabyAI** is a research platform for grounded language learning: a partially observable 2D gridworld environment, [[MiniGrid]], populated with entities of different colors (the agent, balls, boxes, doors and keys) that the agent can pick up, drop and move, and in which doors are unlocked with keys matching their color. Each level is a distribution of missions, an instruction from a synthetic Baby Language together with an initial environment state, and the platform has 19 levels of increasing difficulty built from thirteen named competencies, culminating in the BossLevel. The agent sees, at each step, a $7 \times 7$ partial and egocentric view of the world as a tensor of shape $7 \times 7 \times 3$, in which every tile is encoded by three integers (the type of the object in the cell, its color, and the state of a door), and a Baby Language instruction as a textual string; the Baby Language is a proper subset of English defined by a context-free grammar with $2.48 \times 10^{19}$ possible instructions. The action space is discrete, with seven actions: turn left, turn right, move forward, pick up an object, drop an object, toggle, and done. Rewards are sparse: the agent receives a positive reward only when it satisfies the mission's success criterion within the time-step limit, otherwise zero. The platform also provides a hand-crafted bot agent that simulates a human teacher and can generate demonstrations for every level.

```quote
We have implemented MiniGrid, a partially observable 2D gridworld environment. [...] At each step, the agent receives a 7x7 representation of its field of view (the grid cells in front of it) as well as a Baby Language instruction (textual string). [...] There are seven actions in MiniGrid: turn left, turn right, move forward, pick up an object, drop an object, toggle and done. [...] Observations in MiniGrid are partial and egocentric. By default, the agent sees a square of 7x7 tiles in the direction it is facing. [...] The observations are provided as a tensor of shape 7x7x3. However, note that these are not RGB images. [...] Rewards are sparse for all MiniGrid environments. Each environment has an associated time step limit. The agent receives a positive reward if it succeeds in satisfying an environment's success criterion within the time step limit, otherwise zero.
```

## Remarks

- The environment is single-player: the paper describes one agent acting in the gridworld, and no passage states that several agents act in it.
- The instruction is a textual string given with the visual observation, so the entry records `observation: mixed` rather than `state`: the paper's default observation is the $7 \times 7 \times 3$ tensor of the field of view together with the instruction (Section 3.1 and Section 4.1).
- The reward formula of Appendix B.2, written with the paper's own symbols, is $1 - 0.9 \cdot \mathrm{step\_count}/\mathrm{max\_steps}$: rewards lie between zero and one, and the quicker the mission is completed, the closer to one the reward. The `max_steps` limit differs per mission and depends on the size of the environment and the length of the instruction.
- The Baby Language is defined by the context-free grammar of Figure 2 of the paper, and a verifier checks whether a sequence of actions achieves the goal of an instruction (Section 3.2). Instructions can leave the execution implicit: an agent may have to find a key and unlock a door, or move obstacles out of the way, without this being stated.
- The thirteen competencies of Section 3.3 are ROOM, DISTR-BOX, DISTR, MAZE, UNBLOCK, UNLOCK, IMP-UNLOCK, GOTO, OPEN, PICKUP, PUT, LOC and SEQ; Table 1 lists all current levels and the competencies required to solve them.
- The environment is open source and supports integration with [[OpenAI Gym]] (Section 3.1); the code is at https://github.com/mila-iqia/babyai (Section 3).
- The gridworld environment of the platform is [[MiniGrid]], which the wiki also describes as a library in its own right, from the paper of 2023 that describes its design; this entry follows the 2019 paper that introduced BabyAI.
- The platform includes a bot agent with direct access to a tree representation of the instructions, which executes a stack machine of subgoals and can generate demonstrations or suggest actions for any level (Section 3.4).
- The paper reports a throughput of over 3000 frames per second on a modern multi-core laptop (Section 3.1).
- The count of nineteen levels, and of the competencies, is what the 2019 paper states; later versions of the software are not covered by this entry.
