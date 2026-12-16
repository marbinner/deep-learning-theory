---
type: paper
title: "Dynamical phases of short-term memory mechanisms in RNNs"
authors: [Bariscan Kurtkaya, Fatih Dinc, Mert Yuksekgonul, Marta Blanco-Pozo, Ege Cirakman, Mark J. Schnitzer, Yucel Yemez, Hidenori Tanaka, Peng Yuan, Nina Miolane]
year: 2025
venue: "Proceedings of the 42nd International Conference on Machine Learning (ICML 2025), PMLR 267"
arxiv: "2502.17433"
summary: Shows that trained RNNs on delayed short-term memory tasks use either slow-point manifolds or limit cycles, with the choice governed by delay length, learning rate and post-reaction task structure.
review: draft
---

## What it shows

- Sections 3.1 and 4: rank-2 and full-rank recurrent networks trained on delayed activation and delayed cue-discrimination tasks learn neural sequences through two mechanisms: slow-point manifolds, through which the latent trajectory passes slowly, and limit cycles, whose long periods approximate a sequence inside the trial.
- Section 3.1, Figure 2: in a rank-2 network the learned mechanism depends on the learning rate, and during training a slow-point manifold can evolve into a limit cycle.
- Section 3.2, Figure 3: longer delays favor limit cycles, and adding a 30 ms post-reaction window makes limit-cycle solutions predominate in rank-2 networks; a study of 1600 networks confirms the shift.
- Section 3.3-3.4, Figure 4: analytical toy models predict maximum learning rates scaling as powers of the delay, with exponents in the interval 4 to 5 for slow-point solutions and 2 to 3 for limit-cycle solutions; full-rank experiments with over 65,000 networks find a slow-point exponent of 4.05 plus or minus 0.10 and a limit-cycle exponent of 2.72 plus or minus 0.07, and no slow-point solutions when a post-reaction window is present.
- Section 3.4: control experiments with slower intrinsic dynamics and with a task that does not require memory maintenance change or weaken the scaling.

## Limits

- The mechanism classification is based on a numerical discrimination index applied to trained networks, and the full-rank experiments vary learning rate, delay and post-reaction window but not all architecture or initialization choices.
- The toy-model scaling laws are derived in one- and two-dimensional normal forms, which the authors say are not exhaustive and may miss other mechanisms available to higher-dimensional networks.
- The paper studies particular delayed tasks with stochastic gradient descent and does not establish that the slow-point and limit-cycle mechanisms exhaust what trained recurrent networks can use on other memory tasks.
