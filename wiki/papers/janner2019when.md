---
type: paper
title: "When to Trust Your Model: Model-Based Policy Optimization"
authors: [Michael Janner, Justin Fu, Marvin Zhang, Sergey Levine]
year: 2019
venue: "NeurIPS 2019"
arxiv: "1906.08253"
summary: "Introduces model-based policy optimization (MBPO), which augments soft actor-critic's data with many short model rollouts branched from real transitions, and bounds the return to motivate them."
review: draft
---

## What it shows

- Bounds the return of a policy in the true environment from below by its return under a learned model, less a term that grows with the model error and with the divergence between the policy and the policy that collected the data (Theorem 4.1, proved as Theorem A.1).
- Introduces the branched rollout: a rollout that begins at a state under the previous policy's state distribution and then runs $k$ steps under the learned model and the current policy. It bounds the true return from below by the return of the branched rollout, less a term that grows with the model error and the policy divergence (Theorem 4.2, proved as Theorem A.3).
- Shows that the bound of Theorem 4.2 is maximized at $k = 0$ when the model error is measured under the previous policy's distribution, but that measuring the model error under the current policy instead gives a bound whose optimal rollout length is positive when that error is low (Section 4.3 and Theorem 4.3, proved as Theorem A.2). The model error under the current policy is estimated by a linear extrapolation in the policy divergence, whose slope is measured empirically (Figure 1).
- Defines MBPO, the practical algorithm: an ensemble of probabilistic dynamics models, each a Gaussian with diagonal covariance, one member chosen uniformly at random for each step of a rollout; [[Soft actor-critic]] as the policy optimizer; and many short rollouts of length $k$ from states sampled uniformly from the replay buffer, added to a model dataset on which the policy takes several gradient steps per environment step (Section 5, Algorithm 2).
- Reports on MuJoCo continuous-control tasks that MBPO attains final performance comparable to the best model-free algorithms while learning faster than the model-based baselines, and on some tasks an order of magnitude faster than prior model-free methods (Section 6.1 and Figure 2); its performance on Ant at 300 thousand steps matches that of SAC at 3 million steps, and single-step rollouts retain much of the benefit of the model (Section 6.2 and Figure 3).

## Limits

The monotonic-improvement analysis assumes bounded total-variation model error and policy divergence, and its bound, taken literally, is maximized by using no model at all; the modification that justifies model usage replaces the model error with a linear empirical estimate of the error under the new policy, which is measured rather than proved (Section 4.3). The experiments are on simulated continuous-control tasks from MuJoCo, each curve the mean of five trials (Section 6 and Figure 2), and the paper evaluates no other domain.
