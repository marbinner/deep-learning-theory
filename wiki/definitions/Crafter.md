---
type: definition
kind: object
family: environment
aliases: []
summary: "An open-world survival game for reinforcement learning research, with procedurally generated 2D worlds, pixel observations, 17 discrete actions and 22 achievements to unlock."
axis: data
source: "[[hafner2021benchmarking]]"
locator: "Section 3.2"
action-space: discrete
observation: pixels
multi-agent: false
reward: sparse
review: draft
---

**Crafter** is an open-world survival game for reinforcement learning research, introduced by [[hafner2021benchmarking]], that evaluates a wide range of general abilities within a single environment: consistently unlocking all of its achievements requires strong generalization, deep exploration and long-term reasoning. Its mechanics are inspired by Minecraft and were simplified and optimized for research productivity: the player forages for food and water, finds shelter to sleep, defends against monsters, collects materials and builds tools, in worlds that are procedurally generated anew every episode on an underlying grid of $64 \times 64$ cells. The agent's only input is a colour image of size $64 \times 64 \times 3$, a local top-down view of the map around the player with the inventory state below it; the action space is a flat categorical space of $17$ actions; an episode ends when the player's health points reach zero or the limit of $10{,}000$ steps is reached. The reward is a sparse signal that gives $+1$ the first time each of the $22$ achievements is unlocked in an episode, together with $-0.1$ for every health point lost and $+0.1$ for every health point regenerated.

```quote
We introduce Crafter, a benchmark that evaluates a variety of agent abilities in a single environment. [...] The environment uses the Gym interface (Brockman et al., 2016) with visual agent inputs and flat categorical actions. [...] Agent receive color images of size $64\times 64\times 3$ as their only inputs. [...] The action space is a flat categorical space with 17 actions, represented by integer indices. [...] Crafter provides a sparse reward signal that is the sum of two components. The main component is a reward of $+1$ every time the agent unlocks each achievement for the first time during the current episode.
```

## Remarks

- The paper says the world "leverages an underlying grid of 64×64 cells but the agent only observes the world through pixel images" (Section 3.1), and that a unique world is generated for every episode (Section 3.1, Figure 3).
- The observation image shows a local top-down view of the map reaching 4 cells west and east and 3 cells north and south of the player, and below it the inventory state of the player: health points, food, water and rest levels, collected materials and crafted tools; the agent has to learn to read this state out of the image (Section 3.2).
- The $17$ actions let the player move in all four directions along the grid, interact with the object in front of it, go to sleep, place objects and make tools; each object and tool has its own action, and an action whose required materials are missing has no effect (Section 3.2, Appendix F).
- The second reward component, $-0.1$ per health point lost and $+0.1$ per health point regenerated, "only affects the first decimal of the episode return, and ceiling the episode return yields the number of achievements unlocked during the episode", since health points are at most 9 (Section 3.3).
- An episode terminates when the player's health points reach 0, from hunger, thirst, tiredness, a monster, or lava, or when the time limit of 10,000 steps is reached; there is no negative reward for dying (Section 3.2).
- The agent is granted a budget of 1M environment steps, and its performance is measured by the success rates of the 22 achievements, aggregated into a score that is the geometric mean of $1 + s_i$ over the $N = 22$ achievements, minus 1, where $s_i$ is the success rate of achievement $i$: $\exp\bigl(\frac{1}{N} \sum_{i=1}^{N} \log(1 + s_i)\bigr) - 1$ (Section 3.3).
- The environment is single-player: the game is described through "the player" and "the agent" throughout (Sections 1 and 3), and no second agent acts in it. The paper does not use the words "single-agent" or "single-player".
- The environment and its code are available on the project website, and the environment is written purely in Python, so that it can easily be extended with new enemies, resources, items and achievements (Section 5, and https://danijar.com/crafter).
- The paper also releases a dataset of 100 episodes played by 5 human experts, with a score of 50.5%, against at most 10.0% for the reward agents of its baselines (Section 4).

> [!notation]
> - $s_i$ — the success rate of achievement $i$: the fraction of training episodes in which the agent unlocked that achievement at least once.
> - $N$ — the number of achievements of the environment: $N = 22$.
