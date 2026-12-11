---
type: paper
title: "Mastering Diverse Domains through World Models"
authors: [Danijar Hafner, Jurgis Pasukonis, Jimmy Ba, Timothy Lillicrap]
year: 2023
venue: "arXiv preprint; published as Hafner et al., Mastering diverse control tasks through world models, Nature 640:647-653 (2025)"
arxiv: "2301.04104"
doi: 10.1038/s41586-025-08744-2
summary: Introduces DreamerV3, a world-model agent that masters over 150 tasks across diverse domains with one fixed configuration, and collects diamonds in Minecraft from scratch.
review: draft
---

## What it shows

The note describes the arXiv version, arXiv:2301.04104; the authors' project page, https://danijar.com/dreamerv3, links the Nature article of April 2025, https://www.nature.com/articles/s41586-025-08744-2, which carries the same work under the title "Mastering diverse control tasks through world models".

- Introduces [[DreamerV3]], a world-model agent that consists of a world model, a critic and an actor trained concurrently from replayed experience, and that masters over 150 tasks of eight domains — continuous and discrete actions, visual and low-dimensional inputs, dense and sparse rewards — with a single fixed configuration (Abstract, "Learning algorithm", "Benchmarks").
- The world model is a recurrent state-space model whose representations are discrete samples from a vector of softmax distributions, learned with a prediction loss, a KL dynamics loss with free bits and a representation loss with free bits (Equations (1)-(3)).
- The critic learns the distribution of the $\lambda$-returns as a categorical distribution over exponentially spaced bins, trained with the symexp twohot loss, and the actor is updated by the REINFORCE estimator with returns normalized by the range between the 5th and 95th percentile of a batch of returns and an entropy regularizer (Equations (4)-(7)).
- Predictions of rewards and returns are read out through the inverse of the symlog transformation, so that the scale of the targets does not set the scale of the gradients (Equations (8)-(11)).
- In the experiments, one configuration outperforms tuned expert algorithms on Atari, DMLab, Atari100k, proprioceptive and visual control and BSuite, matches the tuned expert algorithm on ProcGen, substantially outperforms PPO across all domains, and is the first algorithm to collect diamonds in Minecraft from scratch, without human data or curricula ("Benchmarks", "Minecraft", Figure 1).
- The paper reports robust learning across six model sizes from 12M to 400M parameters and across replay ratios on Crafter and one DMLab task, with larger models needing less environment interaction ("Scaling properties", Figure 6).

## Limits

The paper reports no theoretical guarantee: the claims about behaviour are scores on eight benchmarks and on Minecraft, trained on a single A100 GPU each, and the ablations are on 14 tasks. The hyperparameters that make it robust — the symlog transformation, the free bits, the 1% unimix, the percentile return normalization and the symexp twohot loss — are the techniques the ablation finds each critical on a subset of tasks but not necessarily on the others. The critic replay loss is applied, as the arXiv version says, to improve value prediction in environments where rewards are challenging to predict, using the imagination returns at the start states of the imagination rollouts as on-policy value annotations ("Critic learning", Equation (5)).
