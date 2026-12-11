---
type: definition
kind: object
family: environment
summary: "A set of continuous control tasks written in Python on the MuJoCo physics engine, with a standardised structure and interpretable rewards, used as benchmarks for reinforcement learning agents."
axis: data
source: "[[tassa2018deepmind]]"
locator: "Abstract; Section 2; Section 4"
action-space: continuous
observation: state
multi-agent: false
review: draft
---

**The DeepMind Control Suite** is a set of continuous control tasks with a standardised structure and interpretable rewards, written in Python and powered by the MuJoCo physics engine, intended as performance benchmarks for reinforcement learning agents. Each task is an infinite-horizon Markov decision process: the state $s$ is a vector of real numbers, with spatial orientations represented by unit quaternions; the action $a$ lies in the unit box $[-1,1]^{\dim(\mathcal{A})}$ except in the LQR domain; and the reward $r(s,a)$ lies in $[0,1]$ except in the LQR domain, with some tasks sparse and taking only the values $0$ and $1$. Tasks have no terminal state or time limit except the LQR domain, where a terminal step has discount $0$ when the state is close to zero. An episode is evaluated over 1000 time steps, and because the rewards are designed so that $r \approx 1$ at or near a goal state, a return is reported on a scale from $0$ to $1000$. An observation is by default a collection of low-dimensional state features, and a wrapper replaces these with, or adds, images from the provided cameras.

```quote
The DeepMind Control Suite is a set of continuous control tasks with a standardised structure and interpretable rewards, intended to serve as performance benchmarks for reinforcement learning agents. [...] Standardised action, observation and reward structures make benchmarking simple and learning curves easy to interpret. [...] With the exception of the LQR domain (see below), the action vector is in the unit box $\mathbf{a}\in\mathcal{A}\equiv\left[-1,1\right]^{\dim(\mathcal{A})}$. [...] The range of rewards in the Control Suite, with the exception of the LQR domain, are in the unit interval $r(\mathbf{s},\mathbf{a})\in[0,1]$. Some tasks have “sparse” rewards $r(\mathbf{s},\mathbf{a})\in\{0,1\}$. [...] By default, Control Suite environments return low-dimensional feature observations. The pixel.Wrapper adds or replaces these with images.
```

> [!notation]
> - $\mathcal{A}$ — the set of actions.
> - $s$ — the state of the environment.
> - $a$ — the action an agent takes.
> - $r$ — the reward function, $r(s,a)$.

## Remarks

- The `observation` above is the default, a collection of low-dimensional state features. A wrapper, `pixels.Wrapper`, replaces them with images or adds images from the provided cameras, and the paper benchmarks a pixel-only agent on $84 \times 84$ RGB frames (Section 4 and Section 6). The entry leaves `reward` empty because the suite has both tasks whose reward varies continuously and is near $1$ at a goal, and sparse tasks whose reward is $1$ within a tolerance of the goal and $0$ outside it (Section 2).
- The suite is single-agent: the paper defines one agent's Markov decision process, with one state set and one action set, and describes no second agent (Section 2).
- The physical model of each domain is defined in MuJoCo's MJCF format (Section 2), and the tasks are organised into the tuples `BENCHMARKING`, `EXTRA` and `ALL_TASKS` (Section 3).
- The tasks differ in the dimensions of their state, action and observation spaces, which the paper gives for each domain (Section 3). This entry gives no single input size for that reason.
- The paper reports baselines for A3C, DDPG and D4PG, with the same hyperparameters across all tasks (Section 6). Those are results about the algorithms and not part of what the suite is.
