---
type: definition
kind: object
family: environment
aliases: [SC2LE]
summary: "A reinforcement learning environment built on the real-time strategy game StarCraft II, with feature-layer observations, a large structured action space, mini-games and a human replay dataset."
axis: data
source: "[[vinyals2017starcraft]]"
locator: "Section 3"
action-space: discrete
observation: pixels
multi-agent: true
reward:
review: draft
---

**The StarCraft II Learning Environment** (SC2LE) is a reinforcement learning environment built on the real-time strategy game StarCraft II, in a collaboration between DeepMind and Blizzard. Its release consists of three components: a Linux StarCraft II binary, the StarCraft II API, which starts a game, returns observations, takes actions and reviews replays, and PySC2, an open-source Python environment that wraps the API and defines the action and observation specification. The main observation is a set of feature layers rendered at $N \times M$ pixels: a minimap, a coarse view of the whole world, and a screen, a detailed view of the part of the world in the player's on-screen view, each layer a scalar or categorical property such as unit type, hit points, owner or visibility. An action $a$ is a function identifier $a^0$ together with the sequence of arguments $a^1, \dots, a^J$ that the identifier requires, and the environment defines approximately 300 function identifiers with 13 types of arguments, ranging from binary to a point on the discretised two-dimensional screen. The reward of the full game is either the ternary reward $r = 1$ for a win, $r = 0$ for a tie and $r = -1$ for a loss, received at the end of the game, or the Blizzard score, the running game score that increases with resources mined and with units and buildings alive; each mini-game defines its own reward in its map file. A full game is a 1v1 match in which two players compete for resources and influence with imperfect information, and the release includes seven mini-games and a dataset of human replays.

```quote
The main contribution of our paper is the release of SC2LE, which exposes StarCraft II as a research environment. The release consists of three sub-components: a Linux StarCraft II binary, the StarCraft II API, and PySC2 (see figure 1). [...] Using this API we built PySC2, an open source environment that is optimised for RL agents. PySC2 is a Python environment that wraps the StarCraft II API to ease the interaction between Python reinforcement learning agents and StarCraft II. PySC2 defines an action and observation specification, and includes a random agent and a handful of rule-based agents as examples. It also includes some mini-games as challenges and visualisation tools to understand what the agent can see and do.
```

> [!notation]
> - $N$, $M$ — the height and width, in pixels, of a rendered feature layer.
> - $a$ — an action, written as a function identifier $a^0$ and its arguments $a^1, \dots, a^J$.
> - $J$ — the number of arguments that an action's function identifier takes.
> - $r$ — the reward at the end of a game.

## Remarks

- The source writes `L` for the number of arguments of an action; the wiki reserves $L$ for the depth, so this note writes $J$.
- The `observation` above is the default: sets of feature layers rendered at a configurable resolution. PySC2 also returns non-spatial observations, among them the amounts of gas and minerals collected, the available actions, selected-unit details and build queues (Section 3.2), and the entry gives the main spatial observation. The API does not render RGB pixels, and the paper says a rendered API would come in a later release (Section 3.2). The raw API instead returns a list of all visible units with their properties and no visual component (Section 3.5).
- The `reward` is left empty because the full game has two reward structures, the ternary outcome and the running Blizzard score, and each mini-game defines its own reward in its map file (Sections 3.1 and 3.4).
- The `multi-agent` value is `true`: the paper describes the full game as a multi-agent problem with several players interacting, and at a lower level each player controls hundreds of units (Abstract and Section 1). The baseline experiments play one agent against the built-in AI in a Terran versus Terran match (Section 4.4.1).
- The environment is played in lock-step, so that an agent may compute for as long as it needs at each time step, rather than in real time (Section 6).
- The paper reports supervised baselines on a set of 800K human games from Blizzard's ranked 1v1 ladder, and the abstract describes an accompanying dataset of game replay data from human expert players (Abstract and Section 5). The number 800K is the set used for those experiments and is not stated as the size of the released dataset.
