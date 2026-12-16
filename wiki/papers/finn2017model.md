---
type: paper
title: "Model-Agnostic Meta-Learning for Fast Adaptation of Deep Networks"
authors: [Chelsea Finn, Pieter Abbeel, Sergey Levine]
year: 2017
venue: International Conference on Machine Learning (ICML) 2017
arxiv: "1703.03400"
summary: "Proposes MAML: train the initial parameters of any model trained by gradient descent so that a few gradient steps on a new task perform well on it, with state-of-the-art few-shot classification results."
review: draft
---

## What it shows

- Formalizes the meta-learning problem setting: tasks drawn from a distribution, a learner trained on sampled tasks with $K$ examples, and meta-performance measured on new tasks after learning from $K$ samples (Section 2.1).
- Proposes MAML: train the parameters so that one or a few gradient steps on a new task's loss, from those parameters, minimize the task's loss across the tasks (Section 2.2, Eq. (1)).
- Shows the algorithm is model-agnostic: it applies to fully connected and convolutional networks, to regression and classification with cross-entropy or mean-squared error, and to policy-gradient reinforcement learning (Section 3).
- Reports state-of-the-art 5-way few-shot accuracy on held-out Omniglot characters and on MiniImagenet, 20-way few-shot accuracy on Omniglot, good few-shot sinusoid regression, and faster adaptation to new goals in 2D navigation and MuJoCo locomotion than pretraining or random initialization (Section 5).
- Reports that a first-order approximation that drops the backward pass through the gradient update performs nearly as well as full MAML on MiniImagenet, with about a 33% speed-up (Section 5.2).

## Limits

The paper states no theorem: its claims are the algorithm, its generality across model types and domains, and the experiments. The meta-objective is the average of the task losses after one inner-loop step, and the source does not bound what its minimizer does on new tasks; the generalization analyses of meta-learning are later work, collected on [[Meta-learning theory]].
