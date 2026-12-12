---
type: paper
title: "Mastering Atari Games with Limited Data"
authors: [Weirui Ye, Shaohuai Liu, Thanard Kurutach, Pieter Abbeel, Yang Gao]
year: 2021
venue: "NeurIPS 2021"
arxiv: "2111.00210"
summary: "Introduces EfficientZero, a model-based reinforcement learning algorithm built on MuZero that reaches superhuman scores on the Atari 100k benchmark with 100 thousand environment steps per game."
review: draft
---

## What it shows

- Introduces [[EfficientZero]], a sample-efficient model-based visual reinforcement learning algorithm built on MuZero, with three changes to MuZero: a self-supervised consistency loss that supervises the learned dynamics function on the representation of the next observation, an end-to-end prediction of the value prefix by an LSTM over the unrolled states, and a model-based off-policy correction that shortens the unroll of the stale trajectory and bootstraps from the root value of a new search with the current policy (abstract, Sections 4.1–4.3).
- The value prefix, the discounted sum of the predicted rewards over the unrolled steps, is predicted end to end from the unrolled states by an LSTM of 512 hidden units, instead of by summing per-step reward predictions; this is reported to handle the state aliasing problem of long unrolls (Section 4.2, Appendix A.1).
- The off-policy correction replaces the bootstrapped value of the $k$-step target with the root value of a Monte Carlo tree search run with the current policy, after unrolling only $l$ observed rewards, where $l$ shrinks the older the trajectory is (Section 4.3, Equation (4), Appendix A.4).
- The consistency loss trains the dynamics function in a SimSiam framework, with two projector networks and the gradient of one branch stopped, and unrolls the dynamics function for 5 further steps (Section 4.1, Appendix A.1).
- On the Atari 100k benchmark, 26 games with 100 thousand environment steps each, EfficientZero reached a mean human-normalized score of 1.904 and a median of 1.160, the first agent above the human performance on the benchmark with that little data, outperforming the previous state of the art SPR by 170% and 180% in mean and median (Section 5.2; the paper's Table 1 reports 1.943 and 1.090 for the same runs, and the abstract 194.3% and 109.0%).
- On three low-dimensional DMControl 100k tasks, with continuous actions discretized into 5 slots per dimension, it outperformed CURL and was comparable to state SAC, which observes the ground-truth states (Section 5.2, Table 2).
- Ablations over the 26 games show each of the three components matters, the consistency loss the most: the mean normalized score falls from 1.943 to 0.881 without it, to 1.482 without the value prefix and to 1.475 without the off-policy correction (Section 5.3, Table 3).

## Limits

The paper reports experiments and no theory. The Atari results are three runs with 32 evaluation seeds, on 26 of the games of the Arcade Learning Environment, and the DMControl results are on three low-dimensional tasks chosen because the search-based methods cannot handle continuous actions without discretization (Sections 5.1 and 5.2, Appendix A.5). The comparison with MuZero uses the authors' own implementation of MuZero with the same hyperparameters (Section 5.1). The self-supervised consistency loss and the SimSiam framework it borrows are cited, not proven, to be the reason for the gain; the decoder reconstruction of Figure 4 and the value-error tables are observations (Sections 4.1, 5.3).
