---
type: definition
kind: object
family: environment
summary: "A library of small 2D goal-oriented grid worlds for reinforcement learning, in which an agent sees a top-down view limited to a fixed distance or the whole environment, its direction and a text mission, and acts with seven discrete actions."
axis: data
source: "[[chevalier2023minigrid]]"
locator: "Section 2.2"
action-space: discrete
observation: mixed
multi-agent: false
reward: sparse
review: draft
---

**MiniGrid** is a library of small, goal-oriented two-dimensional grid worlds for reinforcement learning. Each environment is a grid of tiles, and a tile is either empty or holds an object such as a wall, a key or a goal; different arrangements of tiles make tasks of different complexity, such as going to an object named in the mission, and by default the transition function is deterministic. Each environment is a partially observable Markov decision process: the agent sees a top-down image of its view, which can be limited to a fixed distance or cover the whole environment, together with an integer that gives the direction it faces and a text instruction, the mission, that says what to do and can change when the environment resets. The action space is discrete and the same in every environment, with seven actions: turn left, turn right, move forward, pick up, drop, toggle and done; an action that does not apply in a state has no effect. The default reward is sparse and non-zero only when the mission is accomplished, and it can be changed by overwriting the environment's reward function. The library is written in Python, uses NumPy for the grid world and its graphics, and follows the Gym, now Gymnasium, environment interface, so that a new environment is built from a small set of functions that place walls, objects and the agent on a grid.

```quote
Each Minigrid environment is a 2D GridWorld made up of $n\times m$ tiles where each tile is either empty or occupied by an object, e.g., a wall, key, or goal. [...] By default, agent observations ($\mathcal{O}$) are a dictionary with three items: ‘‘image’’, ‘‘direction’’, and ‘‘mission’’. [...] The agents have a discrete action space ($\mathcal{A}$) of seven options [...] The default reward function ($\mathcal{R}$) for the environment is sparse such that the reward is only non-zero when the mission is accomplished.
```

## Remarks

- `observation: mixed` is read from the default observation of Section 2.2, a dictionary of three items: the image is a top-down render of the agent's view, the direction is an integer, and the mission is text. The image can be limited to a fixed distance or cover the whole environment; Figure 3 marks the partial observation that the agent receives in the environments it shows.
- `action-space: discrete` is the seven actions of Section 2.2, and `reward: sparse` is the default reward, which is non-zero only when the mission is accomplished. The paper says the reward function can be overwritten for other needs, so the two properties describe the default and not every environment that the library can build.
- `multi-agent: false` is read from the paper's description of a single agent in the environments it presents; the paper does not discuss multi-agent settings.
- The library existed before this paper, which is the first academic paper to describe its design philosophy and environment API: the paper says the libraries were originally created at Mila - Québec AI Institute, and that "to date, no academic paper has explained the design philosophy, environment API, or provided a case study for users" (Section 1; Section 2.1).
- The paper is about both Minigrid and its 3D counterpart Miniworld; only Minigrid is described here. Miniworld observes an RGB image of the world from the agent's perspective and adds a move-back action, for eight discrete actions (Section 2.3).
- The libraries are released under the Apache-2.0 licence, and their code and documentation are at https://github.com/Farama-Foundation/Minigrid and https://minigrid.farama.org (Abstract; Appendix C).
