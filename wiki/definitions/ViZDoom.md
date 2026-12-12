---
type: definition
kind: object
family: environment
summary: "A platform for reinforcement learning research from raw visual information, built on the Doom game engine: an agent plays the first-person shooter using only the screen buffer, with scenario-defined actions, rewards and terminal conditions."
axis: data
source: "[[kempka2016vizdoom]]"
locator: "Section I; Section III-B; Section III-C1; Section III-C2"
action-space: discrete
observation: pixels
multi-agent: false
reward:
built-from:
review: draft
---

**ViZDoom** is a software platform for machine learning research from raw visual information, built on the modernized open-source ZDoom version of the original Doom game engine, that turns the first-person shooter into a reinforcement learning environment: the agent (bot) plays Doom using only the screen buffer, so its observation is the rendered first-person view of a 3D world, and its actions correspond to keyboard buttons (or their combinations) and mouse actions. The API, written in C++ with bindings for Python and Java, gives full control over the underlying Doom process and makes some game state variables such as the player's health or ammunition available directly. Rewards and terminal conditions are defined by the scenario: a scenario programs the environment mechanics, defines terminal conditions (e.g., "killing a certain monster", "getting to a certain place", "died") and rewards (e.g., for "killing a monster", "getting hurt", "picking up an object"), so that scenarios differ by maps, environment elements, non-player characters, rewards, goals and actions available to the agent. The synchronous player mode, in which the game engine waits for the decision maker and the run is deterministic, is what reinforcement learning uses; an asynchronous multiplayer mode allows games of up to eight players, human or bots, over a network.

```quote
ViZDoom provides features that can be exploited in different kinds of AI experiments. The main features include different control modes, custom scenarios, access to the depth buffer and off-screen rendering eliminating the need of using a graphical interface. [...] In addition, ViZDoom provides an asynchronous multiplayer mode, which allows games involving up to eight players (human or bots) over a network. [...] One of the most important features of ViZDoom is the ability to run custom scenarios. This includes creating appropriate maps, programming the environment mechanics (“when and how things happen”), defining terminal conditions (e.g., “killing a certain monster”, “getting to a certain place”, “died”), and rewards (e.g., for “killing a monster”, “getting hurt”, “picking up an object”).
```

## Remarks

- `action-space: discrete` is read from the API's actions, which correspond to keyboard buttons (or their combinations) and mouse actions (Section III-B), and from the paper's scenarios, whose actions are sets of buttons: three in the basic scenario (left, right, shot) and four in the medikit-collecting one (move forward/backward, turn left/right) (Sections IV-A1 and IV-B1). The paper never says in words whether the action space is discrete or continuous.
- `observation: pixels` is read from the platform's defining feature, that a bot plays "using only the screen buffer" (Section I), and from the paper's states, which are the rendered frames: a $60 \times 45$ 3-channel RGB image in the basic scenario and a $120 \times 45$ one with health and tick number in the medikit-collecting scenario (Sections IV-A3 and IV-B2). The API also makes some game state variables such as health or ammunition available directly, so a scenario can add non-pixel inputs; the entry names the screen buffer, which is what makes the platform a visual one.
- `multi-agent: false` is the paper's description of the setting: one agent acts in the game, in the player modes, while a human player is in control in the spectator modes and the agent only observes (Section III-C1). The platform does provide an asynchronous multiplayer mode for games of up to eight players, human or bots, over a network (Section III-C1), and a synchronous multiplayer mode is listed as future work (Section V); the entry describes the environment an agent is trained in, as the paper's experiments use it.
- `reward` is left empty: the reward belongs to the scenario, defined with its scripts, and the paper's two scenarios differ in it. In the basic scenario the agent scores 101 points for killing the monster, $-5$ for a missing shot and $-1$ for each action (Section IV-A1); in the medikit-collecting scenario it scores 1 point for each tick, is punished $-100$ points for dying, and training adds shaping rewards of 100 and $-100$ points for a medikit and a vial that do not count to the final score (Section IV-B1). No reward of the platform as a whole is stated, so the entry leaves the property empty rather than give one value to the scenarios that differ.
- The paper describes the platform as of 2016, when ViZDoom had reached version 1.0.1 (Section V); later versions and the scenarios added to them are not part of what this definition states.
