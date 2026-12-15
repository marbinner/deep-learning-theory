---
type: paper
title: "Learning on a Razor's Edge: Identifiability and Singularity of Polynomial Neural Networks"
authors: [Vahid Shahverdi, Giovanni Luca Marchetti, Kathlén Kohn]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2505.11846"
summary: "For polynomial MLPs and CNNs, proves generic finite identifiability and shows that subnetworks of MLPs yield singular neurons in the neuromanifold that are critically exposed, while CNNs behave differently."
review: draft
---

## What it shows

- For a polynomial MLP with $d_i>1$ for $i=0,\dots,L-1$ and a generic polynomial activation of sufficiently high degree, the generic fiber of the parametrization is finite and the neuromanifold has the full parameter dimension (Theorem 4.1).
- For an MLP whose polynomial activation has more than the dimension of the neuromanifold in non-vanishing coefficients, every [[A-subnetwork of a polynomial MLP|A-subnetwork]] meeting the stated width condition represents a singular point of the neuromanifold (Theorem 4.2); see [[Subnetworks of a polynomial MLP are singular points of its neuromanifold]].
- When the activation vanishes at zero, strict subnetworks of an MLP are critically exposed: any open set of strict subnetworks contains critical points of the quadratic loss for a non-negligible set of datasets (Theorem 4.3).
- For polynomial CNNs, the parametrization is regular away from the zero fiber, generically one-to-one with finite remaining fibers (Theorem 4.4); subnetworks yield singularities but no critically exposed set away from zero (Proposition 4.5, Theorem 4.6).
- The paper leaves the full characterization of singularities and the type (minimum, saddle, maximum) of critical points for polynomial MLPs open (Section 5).

## Limits

- Most results require generic polynomial activations of large degree or many non-vanishing coefficients, and MLP subnetworks are shown to give singularities without proving that all singularities arise this way.
- The analysis concerns criticality of the loss, not whether the critical points are local minima or saddles, and not the dynamics of gradient descent.
- Extensions to non-polynomial activations are sketched but not proved in detail (Remark 4.1, Section 5).
