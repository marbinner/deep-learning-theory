---
type: paper
title: "Reinforcement Learning from Diverse Human Preferences"
authors: ["Wanqi Xue", "Bo An", "Shuicheng Yan", "Zhongwen Xu"]
year: 2024
venue: "International Joint Conference on Artificial Intelligence (IJCAI 2024)"
arxiv: "2301.11774"
summary: "Stabilizes preference-based reinforcement learning under diverse, inconsistent human feedback by constraining the reward model's latent space to a fixed reference distribution and ensembling reward models by their confidence."
review: draft
---

## What it shows

- Identifies the problem: preference-based reinforcement learning fed with crowd-sourced preferences that are "inevitably unreliable, inconsistent, or even adversarial" suffers severe fluctuations in reward learning and collapse of policy learning (Sections 1 and 3).
- Method: the reward model maps each state-action pair to a Gaussian latent space; a KL penalty pulls the latent distribution towards a fixed non-parameterized reference distribution with strength $\kappa$, which the paper finds must be large for the method to work (Sections 3.1 and 3.2). A confidence-based ensemble of $N$ such models aggregates their predicted rewards, up-weighting the models whose latent distributions are far from the reference (Section 3.3).

> [!notation]
> - $\kappa$ — the strength of the constraint that pulls the reward model's latent distribution towards the fixed reference distribution; the source writes it `\phi`.
> - $N$ — the number of reward models in the confidence-based ensemble.

- **Remark 1**: controlling the divergence between the latent space and the reference distribution is equivalent to minimizing an upper bound on the mutual information between the state-action pair and the latent variable (Section 3.2, with proof).
- Experiments on Walker walk, Cheetah run and Quadruped walk from DeepMind Control Suite and three Meta-world tasks, with PEBBLE as the backbone and 100 scripted bounded-rational annotators generated from the ground-truth rewards: PEBBLE alone loses about half its oracle performance on Walker walk under the annotators, while the augmented method nearly matches the oracle on Walker walk and learns a feasible policy on Quadruped walk, where PEBBLE learns none (Sections 4.1 and 4.2).
- Ablations: performance improves as the constraint strength $\kappa$ increases over the values tried, from 1 to 100 (for example in Cheetah run the performance increases from around 200 to 400 and finally reaches near 600); ensembling beats both a single model and simple averaging; with one bounded-rational annotator both methods stay below the oracle, and the gain over PEBBLE grows with the number of annotators, becoming significant at 100 (Section 4.3).

## Limits

The "diverse feedback" is simulated: each scripted annotator computes its preferences from the ground-truth reward through a stochastic Bradley-Terry model with its own temperature, myopia, mistake probability and tie threshold, so every annotator's preferences are a noisy image of one true reward. The source does not report any attempt to recover individual annotators' rewards or the number of annotators; its claim is that a single shared reward model is stabilized and approaches the oracle. The results are empirical, on six simulated tasks, with five runs each.