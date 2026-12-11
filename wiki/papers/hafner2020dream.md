---
type: paper
title: "Dream to Control: Learning Behaviors by Latent Imagination"
authors: [Danijar Hafner, Timothy Lillicrap, Jimmy Ba, Mohammad Norouzi]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020), oral"
arxiv: "1912.01603"
summary: Introduces Dreamer, a model-based reinforcement learning agent that learns long-horizon behaviours from images by learning an action model and a value model on trajectories imagined in the latent space of a learned world model.
review: draft
---

## What it shows

The note describes the arXiv version, arXiv:1912.01603; the authors' project page, https://danijar.com/project/dreamer/, lists the paper as ICLR 2020 (oral) and NeurIPS Deep RL Workshop 2019 (oral).

- Introduces [[Dreamer]], an agent that learns a latent dynamics model from past experience and then learns an action model and a value model in the compact latent state space of that model, on trajectories imagined from the model rather than on the real environment (Sections 2 and 3, Algorithm 1).
- The value model regresses an exponentially weighted average of $k$-step value estimates, so that the action model accounts for rewards beyond a finite imagination horizon; the action model is updated by propagating the gradients of those estimates back through the learned dynamics (Equations (4)-(8)).
- In the experiments, Dreamer reaches an average score of $823$ across 20 visual control tasks of the DeepMind Control Suite after $5\times10^{6}$ environment steps, against $786$ for D4PG after $10^{8}$ steps, and learns with the same hyper-parameters on all continuous tasks (Section 6, Figure 6).
- Dreamer also learns on a subset of Atari games and DeepMind Lab levels with discrete actions and early termination (Appendix C, Figure 9).

## Limits

The paper reports no theoretical guarantee: the claims about behaviour are scores on 20 simulated control tasks and a subset of Atari and DeepMind Lab, averaged over 5 seeds for the continuous tasks, and the world model is learned by reconstruction unless stated. The authors write that agents that purely learn through world models are not yet competitive on the discrete-action domains, and that reward prediction alone was not a sufficient learning signal in their experiments.
