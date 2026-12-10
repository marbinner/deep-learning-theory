---
type: paper
title: "The information bottleneck method"
authors: [Naftali Tishby, Fernando C. Pereira, William Bialek]
year: 2000
venue: "arXiv preprint"
arxiv: "physics/0004057"
summary: "Introduces the information bottleneck method: a trade-off between compressing an input and preserving the information it carries about a target, with self-consistent equations for the optimal encoder."
review: draft
---

## What it shows

- Defines the relevant information in a signal $x$ about a target $y$ as the information that $x$ carries about $y$, and formulates the search for a short code $\tilde x$ of $x$ that preserves the most information about $y$ as a constrained optimization problem (Section 3).
- Proposes the information bottleneck Lagrangian, the mutual information between the input and the code less a positive multiple of the mutual information between the code and the target, and derives the self-consistent equations that its optimal solutions satisfy (Sections 3.1 and 3.2).
- Shows that the method is a rate-distortion problem with a distortion measure that emerges from the joint statistics of the input and the target, and gives an iterative algorithm that generalizes the Blahut–Arimoto algorithm (Sections 2 and 3.3).

## Limits

- The paper is a method paper: it does not train a neural network, and it makes no claim about the layers of one. Its examples are of the method itself.
- The derivation assumes that the input and the code take finitely many values, and exact minimal sufficient statistics need not exist for a general joint distribution (Section 3.1).