---
type: definition
kind: object
family: environment
summary: "A toolkit for reinforcement learning research: a growing collection of environments under one common interface, versioned so that results remain meaningful and reproducible, with a Monitor that records runs and a website of scoreboards."
axis: data
source: "[[brockman2016openai]]"
locator: "Section 1; Section 2; Section 3; Section 4"
built-from: ["[[Arcade Learning Environment]]", "[[MuJoCo locomotion tasks]]", "[[Go]]", "[[ViZDoom]]"]
multi-agent: false
review: draft
---

**OpenAI Gym** is a toolkit for reinforcement learning research: a collection of tasks called environments, each a partially observable Markov decision process, that all expose one common interface, together with a website of scoreboards where users post their results and compare algorithms. Only the environment is abstracted, not the agent, so that a user may write an agent that updates online or one that updates in batches. An episode begins with a call to `reset`, which samples an initial state from a distribution and returns the first observation; at each step the agent calls `step` with an action, and the environment returns the next observation, a reward, a boolean flag that says whether the episode has reached a terminal state, and an info object, and the interaction continues until the flag is true. The goal is to maximize the expectation of the total reward per episode, and to achieve a high level of performance in as few episodes as possible. The environments are versioned, so that any change to one is accompanied by an increase in its version number, as Cartpole-v0 becomes Cartpole-v1, and by default each is instrumented with a Monitor that records every step and reset, can record a video periodically and is enough to produce learning curves. At the initial beta release the collection held classic control and toy text tasks, algorithmic tasks such as adding multi-digit numbers and reversing sequences, Atari games, Go on 9x9 and 19x19 boards against the Pachi engine, and 2D and 3D robot control tasks in the MuJoCo physics engine, some adapted from RLLab; later environments were built on Box2D and on the Doom game engine through VizDoom.

```quote
OpenAI Gym aims to combine the best elements of these previous benchmark collections, in a software package that is maximally convenient and accessible. It includes a diverse collection of tasks (called environments) with a common interface, and this collection will grow over time. The environments are versioned in a way that will ensure that results remain meaningful and reproducible as the software is updated.
```

## Remarks

- The paper shows the interface of a step in a code snippet whose four return values are named `ob`, `rew`, `done` and `info`: an observation, a reward, a boolean that says whether the episode is complete, and an info object (Section 2). The body uses the names of the two calls, `reset` and `step`, and does not name the return values.
- The paper describes the environments of the initial beta release by family and says only of the Atari games what the agent sees, "with screen images or RAM as input" (Section 4). It gives no action space, no observation and no reward structure for the other families, and it never says whether rewards are dense or sparse, so `action-space`, `observation` and `reward` are left empty.
- `multi-agent: false` rests on Section 5, which lists a multi-agent setting among the extensions the authors hope to make: "It will be interesting to eventually include tasks in which agents must collaborate or compete with other agents." The paper states no multi-agent task in the collection it releases.
- The paper says the collection "will grow over time" (Section 1). The environments above are those of the initial beta release and of the additions named in Section 4, not those of later versions of the software.
- The paper defines the environment as a partially observable Markov decision process and stresses that it does not include an agent class or specify the agent's interface (Section 2).
