---
type: paper
title: "Observation and inverse problems in coupled cell networks"
authors: [Romain Joly]
year: 2012
venue: "Nonlinearity 25(3), 657-676"
arxiv: "1103.1720"
doi: 10.1088/0951-7715/25/3/657
summary: "Shows that in a network of coupled differential equations with generic interactions, two motions that agree for a short time in one cell on which all others act agree in every cell, except perhaps where both stand still."
review: draft
---

## What it shows

A coupled cell network is a system of differential equations on a directed graph. Each cell has its own state, a point of a torus of any finite dimension. The speed of a cell is a continuously differentiable function of the states of the cells that have an arrow to it. An *observation cell* is a cell on which every other cell acts, directly or through other cells. The results hold for a given graph and generic interactions: for all vector fields that respect the graph, outside a set that is negligible in the sense of topology (the complement of a countable intersection of open dense sets).

- If two solutions of the same equation agree in one observation cell during some time interval, then they agree in all cells at all times, except perhaps in cells where both are constant (Theorem 1.2).
- The exception is not needed if every cell acts on itself, or if each set of cells other than the empty set and the whole network has direct inputs of larger total dimension than its own (Theorem 1.2). Without such a condition it is needed: in a network of two cells that act only on each other, two different equilibria can agree in one cell, and small changes of the equations do not remove this (Section 3.3).
- If one cell is constant during some time interval, then it and all cells that act on it, directly or through others, are constant for all time. The same holds for periodic motion with a given period, if it is seen for longer than one period (Theorem 1.3).
- If one observation cell converges to a constant, then the whole network converges to one equilibrium (Theorem 1.4).
- The author states further versions as claims with sketched proofs: for states in Euclidean space, for almost all interactions in the sense of prevalence, a notion of probability one for spaces of functions, and for discrete time if the cell is observed for enough steps (Claims 6.1, 6.3 and 6.4).

## Limits

- Both solutions in Theorem 1.2 belong to the same equation. So the theorem says that one observation cell determines the state of the network when the interactions are known. It does not say that one cell determines the interactions.
- Each cell has an interaction function of its own. The paper does not treat networks in which several cells share one function: the author writes that this "increases the difficulty of the problem" and that such symmetries "could be an interesting subject of future research" (Section 1).
- A generic statement says nothing about one given equation. The author writes that it is meaningless if the interactions are precisely determined, as in networks that follow simple physical laws (Section 1).
- The proofs give no method to compute the state from the observed cell and no bound on the effect of noise.
