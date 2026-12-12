---
type: definition
kind: object
family: environment
summary: "Datasets for Deep Data-Driven Reinforcement Learning: a suite of simulated tasks and offline datasets — Maze2D, AntMaze, Gym-MuJoCo, Adroit, FrankaKitchen, Flow and CARLA — for benchmarking offline reinforcement learning."
axis: data
source: "[[fu2020d4rl]]"
locator: "Section 1; Section 3; Section 5"
action-space: continuous
observation: mixed
multi-agent: false
reward: sparse
review: draft
---

**D4RL** (Datasets for Deep Data-Driven Reinforcement Learning) is a suite of tasks and datasets for benchmarking progress in offline reinforcement learning, introduced by [[fu2020d4rl]]. The source formalizes the offline reinforcement learning problem within a Markov decision process, a tuple of a state space, an action space, a transition distribution, a reward function, an initial state distribution and a discount factor. Each task consists of an offline dataset, typically $10^{6}$ steps of trajectory samples, for training, and a simulator for evaluation. The domains are Maze2D and AntMaze (navigation, where the data comes from non-Markovian waypoint planners), Gym-MuJoCo (locomotion with suboptimal and mixed policies), Adroit (a 24-DoF simulated hand with human demonstrations and sparse rewards), FrankaKitchen (a 9-DoF robot with multitask human demonstrations), Flow (traffic control with hand-designed controllers) and CARLA (autonomous driving, where the observation is a 48x48 RGB image). The paper gives no action space for the 2D agent of Maze2D; it describes the control of the other domains by degrees of freedom and control channels — an 8-DoF Ant, a 24-DoF hand, a 9-DoF robot, vehicle accelerations in Flow, and the throttle, steering and brake in CARLA. The observation is a state vector in most domains and an image in CARLA. The reward is sparse in AntMaze (0-1, activated upon reaching the goal) and in the Adroit tasks; the paper does not say whether the reward is dense in the other domains.

```quote
Our primary contribution is the introduction of Datasets for Deep Data-Driven Reinforcement Learning (D4RL): a suite of tasks and datasets for benchmarking progress in offline RL. [...] All tasks consist of an offline dataset (typically $10^{6}$ steps) of trajectory samples for training, and a simulator for evaluation. [...] Additionally, for this task we use a sparse 0-1 reward which is activated upon reaching the goal.
```

## Remarks

- The domains and their datasets are listed in Section 5 of the source; the statistics of each dataset, including its size, are in Table 1 of Appendix A.
- The paper gives no action space for the 2D agent of Maze2D, which moves toward a goal. It describes the control of the other domains by degrees of freedom and control channels: an 8-DoF Ant in AntMaze, a 24-DoF hand in Adroit, a 9-DoF robot in FrankaKitchen, vehicle accelerations in Flow, and the throttle, steering and brake in CARLA. The entry records `action-space: continuous` for those domains, whose actions are vectors of continuous quantities, and leaves Maze2D unrecorded.
- The observation differs by domain: a state vector in Maze2D, AntMaze, Gym-MuJoCo, Adroit, FrankaKitchen and Flow, and 48x48 RGB images from the driver's perspective in CARLA. The entry therefore records `observation: mixed` rather than one value.
- The reward is sparse in AntMaze, where a 0-1 reward is activated upon reaching the goal, and in Adroit, whose tasks have sparse rewards and exploration challenges. The paper says nothing about whether the reward is dense in the other domains, including Maze2D, whose reward it does not characterise, so the entry records `reward: sparse` for the two domains the source says are sparse, and the Remark records that the rest are unrecorded.
- The paper describes no second agent in any domain: each task is one agent controlling a robot or a vehicle, and in Flow the other cars are controlled by the intelligent driver model, not by a second learning agent. The entry draws `multi-agent: false` from this absence rather than from a statement of the source.
- The benchmark is evaluated with a normalized score, $100\cdot\frac{\texttt{score}-\texttt{random score}}{\texttt{expert score}-\texttt{random score}}$, where 0 is the average return of an agent acting uniformly at random and 100 that of a domain-specific expert (Section 5 of the source).
- The paper is also the source of the evaluation protocol: hyperparameters are tuned on a designated subset of "training" tasks in each domain, and final performance is measured on "evaluation" tasks without tuning (Section 5 and Appendix D, Table 5 of the source).