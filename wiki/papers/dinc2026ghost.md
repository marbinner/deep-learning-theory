---
type: paper
title: "A ghost mechanism: An analytical model of abrupt learning in recurrent networks"
authors: [Fatih Dinc, Ege Cirakman, Bariscan Kurtkaya, Mert Yuksekgonul, Yiqi Jiang, Mark J. Schnitzer, Hidenori Tanaka]
year: 2026
venue: "Physical Review X 16"
arxiv: "2501.02378"
doi: 10.1103/mjcl-lb4x
summary: Introduces the ghost mechanism, a slow region near a saddle-node remnant that produces abrupt learning on delayed-activation tasks, and derives a critical learning rate that scales inversely with the delay.
review: draft
---

## What it shows

- Sections II.1-II.2: defines a slow point as a local minimum of the squared speed of a continuous-time flow at which the speed is nonzero, and a ghost as a slow point whose transverse directions are stable; near a ghost the dynamics reduce to a one-dimensional saddle-node normal form with one scale parameter.
- Section II.3-II.5: trains the one-dimensional canonical ghost model on a delayed-activation task and derives a critical learning rate that scales inversely with the fourth power of the delay for a mean-squared-error objective, beyond which gradient descent enters a no-learning zone where the model outputs zeros.
- Sections III and IV: reports ghost points and transient slow regions during learning in rank-one, rank-two and full-rank RNNs on delayed-activation, delayed cue-discrimination and delayed match-to-sample tasks; in rank-two delayed cue discrimination, early bistable fixed points are followed by cue-specific ghosts that suppress premature responses.
- Section IV.2 and IV.4: adding trainable ranks stabilizes learning, and lowering output confidence lets networks recover from no-learning zones.

## Limits

- The analytical critical learning rate is derived for a one-dimensional normal-form model with a single parameter and a particular discontinuous-output limit; the paper reports that RNNs have more parameters and do not follow the formula quantitatively.
- The RNN experiments use particular task timings, learning-rate grids and a specific parameterization of the ghost mechanism; the paper does not prove that every trained RNN passes through a ghost.
- The paper studies slow passage near ghost points and oscillatory cycles, not the formation of distinct attractors as the only alternative, and it states that larger rank can allow richer mechanisms.
