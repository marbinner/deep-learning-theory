---
type: paper
title: "Grokking as a First Order Phase Transition in Two Layer Networks"
authors: [Noa Rubin, Inbar Seroussi, Zohar Ringel]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024, as listed on the OpenReview record"
arxiv: "2310.03789"
summary: Analyses two solvable two-layer network models with an adaptive kernel approach extended to mixtures of Gaussians, and argues that grokking is a first-order phase transition between a kernel-regime saddle and teacher-aware minima.
review: draft
---

## What it shows

- Analyses a fully connected one-hidden-layer network with an erf activation learning a teacher that is a linear function plus a scaled cubic Hermite component, and a two-layer squared network on addition modulo a prime, both trained to equilibrium with Langevin dynamics (Sections 2 and 3).
- Reports [[First-order phase transition at the grokking transition]]: in a joint scaling limit of the data size, the width and the noise, the posterior over the input-layer weights becomes exactly a mixture of Gaussians centred on the saddles of its action, and a first-order transition appears when the effective interaction crosses a critical value; in the modular-algebra model the coefficient that measures the test-RMSE then stays constant and falls, which the paper reads as grokking (Sections 3.1 and 3.2).
- Reports that the transition is visible in an ensemble of $200$ trained networks as the sudden appearance of neurons whose weights align with the teacher, and that the same transition persists with delayed generalization away from the equivalent-kernel limit, for finite data sets and finite widths (Sections 3.1.1 and D).
- Reports that a finite fully connected network learns the cubic component of the target with $3000$ samples where the associated neural network Gaussian process would need about $5 \cdot 10^5$ (Section 3.1.1).

## Limits

The analysis is in the equivalent-kernel limit, in which the number of data points is taken to infinity and the summations over the data are replaced by integrals; the paper states that this washes out the generalization gap that characterizes grokking and keeps only the feature-learning mechanism, and it shows the delayed generalization numerically instead. The results concern fully connected networks with one hidden layer, with an erf activation and with a squared activation, in a scaling limit; the extension to other architectures is a conjecture of the paper, not a result.
