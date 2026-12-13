---
type: paper
title: "TD-MPC2: Scalable, Robust World Models for Continuous Control"
authors: ["Nicklas Hansen", "Hao Su", "Xiaolong Wang"]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024, spotlight"
arxiv: "2310.16828"
summary: "Introduces TD-MPC2, a model-based reinforcement learning algorithm that plans by local trajectory optimization in the latent space of an implicit world model, scaled to a 317M-parameter agent over 80 tasks with one set of hyperparameters."
review: draft
---

## What it shows

- Introduces [[TD-MPC2]], a series of improvements to TD-MPC: MLP components with LayerNorm and Mish activations, the SimNorm normalization of the latent state, an ensemble of five action-value networks whose target is the minimum of two subsampled moving averages, discrete regression of rewards and values in a log-transformed space, and a stochastic maximum-entropy policy prior (Section 3, Appendix A).
- The world model is implicit (decoder-free) and consists of five components — an encoder, a latent dynamics model, a reward predictor, a terminal value function and a policy prior; the first four are jointly optimized by joint-embedding prediction, reward prediction and temporal-difference learning (Section 3.1, Equation 3) and the policy prior by maximum-entropy reinforcement learning (Equation 4) — without decoding observations.
- Actions are chosen by Model Predictive Path Integral planning over action sequences evaluated by rolling out latent trajectories, bootstrapped beyond the horizon $H=3$ with the learned terminal value function, warm-started from the previous decision step and guided by samples of the policy prior (Section 3.2, Equation 6).
- For multi-task learning, all components are conditioned on a learnable task embedding of fixed dimension whose $\ell_2$-norm is constrained to be at most 1, and multiple observation and action spaces are accommodated by zero-padding and action masking (Section 3.3).
- Across 104 continuous control tasks from DMControl, Meta-World, ManiSkill2 and MyoSuite, with one set of hyperparameters, TD-MPC2 outperforms the model-free baselines SAC and DrQ-v2 and the model-based baselines TD-MPC and DreamerV3, and is more stable than TD-MPC, which sometimes diverges (Section 4.1, Figure 4).
- Agent capability increases with model and data size: on an 80-task dataset of 545M transitions from the replay buffers of 240 single-task agents, models from 1M to 317M parameters improve consistently, with the normalized score appearing to scale linearly in the log of the number of parameters, and a 317M-parameter agent performs 80 tasks across domains, embodiments and action spaces (Section 4.1, Figure 7, Table 1).
- A 19M-parameter agent pretrained on 70 tasks, finetuned online to each of 10 held-out tasks for 20k environment steps, improves 2x over learning from scratch in the low-data regime (Section 4.1, Figure 8).
- Ablations show that each design choice — the actor, the normalization, the regression objective, the number of action-value networks — contributes to robustness and performance, and that their relative importance is consistent between single-task and multi-task settings (Section 4.1, Figure 9).

## Limits

The experiments are simulations of continuous control, with proprioceptive state observations except for ten image-based DMControl tasks that use a shallow convolutional encoder; extending the algorithm to discrete action spaces is left open (Section 4, Appendix I). The results are empirical: the paper gives no guarantee on the quality of the plan or of the learned model, and notes that a policy obtained by local trajectory optimization is locally optimal and not a solution to the general reinforcement learning problem (Section 2). The scaling study covers model sizes up to 317M parameters and datasets of up to 545M transitions from simulated single-task agents, and the authors state that performance had not saturated at the largest size (Section 4.1).
