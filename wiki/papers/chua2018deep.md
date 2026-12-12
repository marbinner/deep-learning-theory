---
type: paper
title: "Deep Reinforcement Learning in a Handful of Trials using Probabilistic Dynamics Models"
authors: [Kurtland Chua, Roberto Calandra, Rowan McAllister, Sergey Levine]
year: 2018
venue: "Advances in Neural Information Processing Systems 31 (NeurIPS 2018)"
arxiv: "1805.12114"
summary: Introduces PETS, a model-based reinforcement learning algorithm that combines an ensemble of bootstrapped probabilistic dynamics models with trajectory sampling and model predictive control, matching model-free methods with fewer samples.
review: draft
---

## What it shows

- Introduces [[PETS]], a model-based reinforcement learning algorithm built on a probabilistic ensemble (PE) dynamics model — an ensemble of bootstrapped probabilistic neural networks, each trained by the negative log prediction probability on a bootstrap resample of the data, so that the ensemble captures aleatoric uncertainty within a member and epistemic uncertainty across members (Sections 4, 5.1 and 6, Algorithm 1).
- Propagates uncertainty by trajectory sampling (TS): particles are re-sampled at every step from one ensemble member drawn at random (TS1) or kept fixed for the whole rollout (TS∞), so that the spread of particles reflects both uncertainty types (Section 5.1).
- Plans with model predictive control over a planning horizon, sampling each candidate action sequence with the cross-entropy method, updating the sampling distribution on the best of them and executing only the first action of the sequence with the highest mean particle reward, while recording the transition into the dataset (Section 5, Algorithm 1).
- It reaches performance similar to PPO's asymptotic performance, in fewer than 100 trials on all four tasks (under 100K time steps or 100 trials, Section 7.1, Figure 3), and, as the abstract reports, matches the asymptotic performance of model-free algorithms on several challenging benchmark tasks, with 8 and 125 times fewer samples than SAC and PPO on half-cheetah (abstract).
- Among the model choices the ranking in terms of performance is PE, P, DE, D, the probabilistic ensembles performing best in all tasks but cartpole; moment matching is competitive in low-dimensional tasks but is not a reliable MBRL choice in higher dimensions (Section 7.2, Figure 4).

## Limits

The paper reports experiments, not a theorem: the comparisons are on four simulated tasks of MuJoCo, the learning curves of Figure 3 average over 10 experiments of the maximum rewards seen so far, and the analysis of the design choices is empirical (Section 7.2). The initial experiments with a policy learned through the uncertainty-aware models did not yield an effective algorithm by propagating gradients through them, which the authors attribute to chaotic policy gradients (Section 8).
