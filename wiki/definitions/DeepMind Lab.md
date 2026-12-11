---
type: definition
kind: object
family: environment
aliases: [DMLab]
summary: "A first-person 3D game platform, built on the Quake III Arena engine, whose levels give reinforcement learning agents pixel observations, a set of movement, looking and tagging actions and a scalar reward."
axis: data
source: "[[beattie2016deepmind]]"
locator: "Sections 'DeepMind Lab Research Platform' and 'Observations' and 'Actions'"
action-space:
observation: pixels
multi-agent: false
review: draft
---

**DeepMind Lab** is a first-person 3D game platform for reinforcement learning research, built on the ioquake3 version of the Quake III Arena engine, that presents its levels as environments through a lock-stepped interface: after each observation the game is paused until the agent acts. At each step the agent receives a scalar reward, effectively the score of the level, together with pixel observations rendered from the player's first-person perspective as RGB pixels, or in an RGBD format that adds per-pixel depth, and optionally its translational and angular velocities. The paper describes the actions but does not classify the action space: the agent can provide several simultaneous actions to control movement (forward/back, strafe left/right, crouch, jump), looking (up/down, left/right) and, in the laser-tag levels, tagging. The levels of the platform divide into four categories: fruit gathering on a static map, navigation to a goal in a static maze, navigation in a maze generated anew each episode, and laser tag against built-in bots.

```quote
DeepMind Lab is a first-person 3D game platform built on top of id software's Quake III Arena (id software, 1999) engine. [...] The world is rendered with rich science fiction-style visuals. Actions are to look around and move in 3D. [...] At each step, the engine provides reward, pixel-based observations and, optionally, velocity information (figure 1): [...] The reward signal is a scalar value that is effectively the score of each level. [...] The platform provides access to the raw pixels as rendered by the game engine from the player's first-person perspective, formatted as RGB pixels. There is also an RGBD format, which additionally exposes per-pixel depth values, mimicking the range sensors used in robotics and biological stereo-vision. [...] Agents can provide multiple simultaneous actions to control movement (forward/back, strafe left/right, crouch, jump), looking (up/down, left/right) and tagging (in laser tag levels with opponent bots), as illustrated in figure 2.
```

## Remarks

- The paper describes the actions but does not classify the action space, so this entry leaves `action-space` empty. The discreteness is a property of how the papers that use the platform treat it: [[IMPALA]] trains its agents with a discrete action set of nine native DeepMind Lab actions, and [[Dreamer]] evaluates on a subset of Atari games and DeepMind Lab levels, where its agents select one of between 3 and 18 actions — a range the paper states for both domains together (Appendix C), not for DeepMind Lab alone.
- The interaction with the platform is lock-stepped: the engine is stepped forward one simulation step at a time according to a user-specified frame rate, and the game is paused after each observation until the next action or actions arrive (Section "Tailored for machine learning").
- The paper gives the example levels in four categories, shown above from the "Example levels" section; it names the levels of each: `seekavoid_arena_01` and `stairway_to_melon`, `nav_maze_static_0{1,2,3}` and `nav_maze_random_goal_0{1,2,3}`, `random_maze`, and four `lt_` laser-tag levels.
- The reward is given per level's rules: apples and melons give positive rewards and lemons negative ones in the fruit-gathering levels, and tagging a bot gives a reward of $1$ in the laser-tag levels (Section "Example levels"). The paper never says whether its rewards are dense or sparse, so this entry leaves `reward` empty.
- Depth (the RGBD format) and velocity information are offered as optional extra observations (Section "Observations"); `observation` above is what the platform gives by default, pixels plus the scalar reward.
- In the laser-tag levels the agent tags bots controlled by the game's built-in AI (Section "Example levels"); the paper describes no second agent, which is the ground for `multi-agent: false`.
- The paper reports the platform's frame rate at three resolutions on two levels, measured with an agent performing random actions (Section "Results and Performance"); no property of this entry records it.
- Later work trains agents in DeepMind Lab: [[IMPALA]] evaluates on five of its tasks with its discrete action set, and Dreamer is evaluated on the object-collection level with discrete actions and early termination.
