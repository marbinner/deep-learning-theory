---
type: assumption
summary: The training and evaluation tasks are drawn from a task distribution, and each task is an episodic decision problem (an MDP or POMDP) to be solved by interacting with it.
axis: [data, target]
source: "[[laskin2022incontext]]"
locator: "Section 3.2 and Section 4.3"
review: draft
---

The tasks on which the learner is trained and evaluated are drawn from a task distribution. Each task is an episodic decision problem specified by an environment — a Markov decision process or a partially observable Markov decision process — with observations, actions and rewards; at evaluation a task is sampled from the test task distribution and fixed for the evaluation run.

```quote
Dataset Generation: A dataset of learning histories is collected by training $N$ individual single-task gradient-based RL algorithms. To prevent overfitting to any specific task during sequence model training, a task $\mathcal{M}$ is sampled randomly from a task distribution for each RL run. The data generation step is RL algorithm agnostic - any RL algorithm can be distilled. We show results distilling UCB exploration (Lai & Robbins, 1985), an on-policy actor-critic (Mnih et al., 2016), and an off-policy DQN (Mnih et al., 2013), in both distributed and single-stream settings. We denote the dataset of learning histories as $\mathcal{D}$ in Eq. 5.
```

> [!notation]
> - $\mathcal{M}$ — a task: an episodic decision problem with observations, actions and rewards.

## Remarks

- The source's environments are specific instances of this condition: a ten-armed adversarial bandit, Dark Room and Dark Room (Hard) partially observable grid tasks, Dark Key-to-Door, and DMLab Watermaze. The statement notes list the instances used in each experiment.
- The condition permits the task distribution of evaluation to differ from that of training; the source reports an out-of-distribution evaluation on the Adversarial Bandit with reversed arm parity.
- The condition fixes the source of tasks and their episodic form; it says nothing about the architecture that is trained on them or about how context is constructed.
