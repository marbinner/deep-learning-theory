---
type: paper
title: "Dimensional hyperreduction of nonlinear finite element models via empirical cubature with manifold-adaptive weights"
authors: [Joaquín A. Hernández, Sebastian Ares de Parga, Riccardo Rossi]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.03068"
summary: "Replaces the sums over all integration points of a reduced finite element model by sums over few points with positive weights fitted to training runs, first with fixed weights and then with weights that follow the state."
review: draft
---

## What it shows

- **The problem** (Section 3.4). A reduced finite element model still has to sum its projected internal forces over all integration points of the mesh. The values of the summands at the training states are the columns of a matrix $A$ with one row for each point. The aim is a sparse vector $v\ge0$ of new weights with $A^\top v\approx A^\top u$, where $u>0$ holds the finite element weights (Eq. 44).
- **The rule with fixed weights** (Section 3.5). An orthonormal basis $V$ of the column space of $A$ is computed up to a relative tolerance (Eq. 45). The new weights have to integrate the basis functions exactly: $V^\top v=V^\top u$ with $v\ge0$, and the volume of the domain is kept as well (Eqs. 46, 47 and 49). The points with a positive weight are the ones that are kept (Eq. 48).
- **The number of points.** The sparsest solution is NP-hard to find and is not computed. The method reaches as many positive weights as $V$ has columns (Eq. 50). The paper derives this from Carathéodory's theorem for convex cones, since $V^\top u$ is a combination of the rows of $V$ with positive coefficients.
- **Materials with memory** (footnote 4). If the stress depends on the path, "the snapshots cannot be processed independently". Each one keeps its place in the training trajectory, because the update needs the internal variables of the state before it.
- The new part of the paper is a rule in which the weights of the kept points depend on the state (Section 4).

## Limits

- The equality holds for the basis functions, thus for the training states up to the tolerance of the truncation. It is not a statement about other states.
- The paper is about finite element models in mechanics. It has no neural networks and no training by gradient descent.
- The fixed rule matches sums at given states. The paper has no theorem that a simulation with the kept points repeats a full simulation step by step.
- What is said here was read in version 1 on arXiv, of September 2026: the abstract, the beginning of Section 1, and Sections 3.3 to 4.1. The numerical examples were not read.

> [!notation]
> - $A$ — the matrix of the summands: one row for each integration point, one column for each quantity and training state.
> - $u$, $v$ — the vectors of the finite element weights and of the new weights.
> - $V$ — a matrix with orthonormal columns that span the column space of $A$ up to the tolerance.
