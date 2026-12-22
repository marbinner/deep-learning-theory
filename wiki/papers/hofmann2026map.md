---
type: paper
title: "The Map Behind the Flow: Finite-Step Gradient Descent as a Dynamical System"
authors: [Thomas Hofmann]
year: 2026
venue: "arXiv preprint"
arxiv: "2607.04993"
summary: "Studies gradient descent with a fixed step on solvable scalar and factored models as a discrete map, including the burst that carries a two-factor model from just above the stability threshold to just below it."
review: draft
---

## What it shows

- **Approach.** Gradient descent with a fixed step is treated as a discrete dynamical system in models that can be solved: a balanced deep chain of scalars, two factors with a target, wider linear networks, and versions with data, activations and noise.
- **After the edge.** In the scalar chain the onset of instability at a large step is the first bifurcation of the training map.
- **A burst and its end (Section 5.3).** In the model with two scalar factors a start slightly on the unstable side of the stability boundary gives a burst of the residual, which lowers the sharpness. For a small distance $\varepsilon_0$ above the boundary the end lies at $-\varepsilon_0+c\,\varepsilon_0^2$ up to terms of the third order, with a constant $c$ that depends on the learning rate (equation 11).

> [!notation]
> - $\varepsilon_0$ — the learning rate times the sharpness at the start, minus two.
> - $c$ — a constant that depends on the learning rate.

## Limits

- The models are scalar or linear and most steps are full-batch. The law of Section 5.3 is derived from an averaged system.
