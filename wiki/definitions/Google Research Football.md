---
type: definition
kind: object
family: environment
aliases: [GRF, GFootball, "Google Research Football Environment"]
summary: "An open-source reinforcement learning environment in which an agent controls players of a team in a physics-based 3D football simulation, with three observations, a discrete action set and two reward functions."
axis: data
source: "[[kurach2020football]]"
locator: "Section \"Football Engine\""
action-space: discrete
observation: mixed
multi-agent: true
reward:
review: draft
---

**The Google Research Football Environment** is an open-source reinforcement learning environment, built by the Google Brain team on a heavily customized version of the publicly available GameplayFootball simulator, in which an agent controls the players of a team in a physics-based 3D simulation of association football and learns to pass and shoot against an opponent. The engine simulates a full game of 11 players on each team under the standard rules, and the length of a game is counted in frames, a full game being $3000$ frames, which is five minutes at ten frames per second; the opponent team is played by a rule-based bot whose difficulty is one parameter that can be set smoothly between $0$ and $1$. The state the environment returns holds the position and possession of the ball, the coordinates of every player, the active player and the game state, and an observation is any transformation of it: the paper defines three, the rendered screen, the Super Mini Map and a vector of floats. An action $a$ is a discrete command: Table 1 of the paper lists the eight move directions, the short, high and long passes, the shot, do-nothing, sliding (the slide tackle), dribble, sprint and the stop actions stop-dribble, stop-moving and stop-sprint, without giving a count of the set; moving and sprinting are sticky and last until an explicit stop action is performed. The engine has two reward functions: Scoring, which gives $r = +1$ for a goal scored and $r = -1$ for one conceded, and Checkpoint, which adds a shaped term of $+0.1$ the first time the agent's team possesses the ball in each of $10$ regions of the opponent's field, this extra reward being up to $+1$ in an episode and any of it not collected being added when a goal is scored. The environment runs in a stochastic mode by default or in a deterministic one, gives access to several players of one team at once, and is compatible with the OpenAI Gym interface. It ships with the Football Benchmarks, three full games that differ only in the difficulty of the opponent, and with the Football Academy, a diverse set of eleven scenarios.

```quote
The Football Environment is based on the Football Engine, an advanced football simulator built around a heavily customized version of the publicly available GameplayFootball simulator (Schuiling, 2017). [...] The engine implements a full football game under standard rules, with 11 players on each team. [...] The Football Engine includes two reward functions that can be used out-of-the-box: Scoring and Checkpoint. [...] Scoring corresponds to the natural reward where each team obtains a $+1$ reward when scoring a goal, and a $-1$ reward when conceding one to the opposing team. [...] Checkpoint is a (shaped) reward that specifically addresses the sparsity of Scoring by encoding the domain knowledge that scoring is aided by advancing across the pitch: [...] More specifically, we divide the opponent's field in 10 checkpoint regions according to the Euclidean distance to the opponent goal. Then, the first time the agent's team possesses the ball in each of the checkpoint regions, the agent obtains an additional reward of $+0.1$.
```

> [!notation]
> - $s$ — a state of the environment, the data the environment returns after an action.
> - $a$ — an action: one of the discrete commands an agent takes.
> - $r$ — the reward the environment returns with the new state.

## Remarks

- `observation` is `mixed` because the paper defines three representations and calls none of them the default of the environment: the rendered screen, a $1280 \times 720$ RGB image that includes the scoreboard and a small map; the Super Mini Map, four $72 \times 96$ binary matrices, one each for the home team, the away team, the ball and the active player; and a 115-dimensional vector of floats summarizing the players' coordinates, the ball, the active player and the game mode. Pixels and Super Mini Map can be stacked over consecutive time steps. For its experiments the paper selected the stacked Super Mini Map as the default representation of all the Football Benchmarks and Football Academy experiments (Appendix A), and the representation experiments compare all of them, with the pixels resized to $72 \times 96$ and grayscaled (Section "State & Observations", Table 4).
- `action-space` is `discrete` because the actions are commands a player takes from a listed set, and the number of actions a policy has depends on how many players it controls: one action per controlled player (Table 1, Section "Multi-Agent Experiments"). The paper gives no size for the action space, so the entry says only that it is discrete.
- `multi-agent: true` is read from the environment, which allows controlling several players from one team simultaneously, as in multi-agent reinforcement learning (Section "Multi-Agent Experiments"); for self-play, one can replace the opponent bot with any trained model (Section "Opponent AI Built-in Bots"). The multi-agent experiments the paper reports train with Impala in the 3 versus 1 with Keeper scenario of the Academy, with the number of players the policy controls varied from 1 to 3 (Table 3).
- `reward` is left empty because the engine ships two reward functions, Scoring and Checkpoint, both used in the paper's experiments, and lets wrappers add further ones; Scoring is the sparse one and Checkpoint the shaped one (Section "Rewards"). The paper says the Football Benchmarks are meant to be useful for studying "sparse rewards" (Section "Football Benchmarks").
- The engine is written in C++ and the paper reports about $140$ million steps per day on a single hexa-core machine (Section "Technical Implementation & Performance"). Players of one team differ in statistics such as speed and accuracy and get tired over time, while both teams have the same set of players (Section "Supported Football Rules").
- The paper reports an experiment in which an agent trained against a frozen version of a first agent, which was itself trained against the built-in bot on the standard 11 versus 11 medium scenario, beats that agent consistently while its performance against the built-in bot is poor, which the paper presents as a lack of transitivity across the agents (Table 2).
