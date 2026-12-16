---
type: paper
title: "A Bifurcation Theory for the Equilibria of Modern Hopfield Networks"
authors: [Vincenzo Maria Schimmenti, Matteo Ciarchi]
year: 2026
venue: "arXiv preprint arXiv:2609.07757"
arxiv: "2609.07757"
summary: Derives stability and bifurcation criteria for the fixed points of modern Hopfield networks from a convex-dual formulation and applies them to random, block-correlated and hierarchical patterns, MNIST and hematopoiesis data.
review: draft
---

## What it shows

- Recasts the fixed-point problem of a modern Hopfield network as maximization of a convex-dual functional over the pattern simplex, with a quadratic term set by the pattern Gram matrix and an entropy term set by the inverse temperature.
- Derives a stability criterion from the projected Gram matrix and uses it to describe how increasing the inverse temperature produces bifurcations that localize fixed points on increasingly correlated subsets of patterns.
- For block-structured patterns, identifies an analytic regime with two successive transitions (uniform to block-localized to single-pattern) and a regime where block size is small enough that there is a single transition; numerical fixed points of random block-Gram matrices show the same alternatives.
- Derives a continuum-layer free energy for infinitely hierarchical patterns whose maximization selects the localization level, and finds that spectral separation in the Gram matrix gives staged symmetry breaking whereas a featureless spectrum gives abrupt one-step selection.
- Applies the framework to MNIST patterns in an autoencoder latent space and to hematopoietic cell identities, finding hierarchical localization of fixed points that tracks the correlation structure of the data.

## Limits

- The local stability and bifurcation analysis determines fixed points and their local loss of stability; it does not by itself settle which attractor is reached from a given initial state when multiple fixed-point branches coexist.
- The continuum hierarchy criterion is derived under monotone profiles of block size and intra-block correlation and gives a criterion in terms of the concavity of the level energy; the application to MNIST and hematopoiesis is numerical and data-specific.
- The framework concerns equilibrium fixed points and bifurcations of modern Hopfield networks, not finite-time retrieval capacity or the storage capacity of classical binary Hopfield networks.
