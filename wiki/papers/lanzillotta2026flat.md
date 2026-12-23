---
type: paper
title: "Flat oceans: vast convex invariance at the end of training"
authors: [Giulia Lanzillotta, Thomas Hofmann]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.35280"
summary: "Constructs large convex sets of parameters on which the outputs of a network on a given dataset stay the same. For the ReLU many of the directions come from units that are silent on a part of the data."
review: draft
---

## What it shows

- **The question.** Which changes of the parameters of a trained network leave its outputs on a given dataset the same, exactly or up to a small error? The paper constructs linear spaces of such changes and the size of the region in which they are valid.
- **Changes that no layer sees** (Theorem 4). A change of the matrix of a layer that is zero on all input features of this layer on the dataset leaves every output on the dataset the same, for any activation and at any size of the change.
- **Selective units** (Section 3.3 and Proposition 6). A ReLU unit has the slope zero on the examples on which it is silent. So its row of the matrix may be changed by any vector that is orthogonal to the features of the examples on which it is active. The input of the unit on the other examples can change, and its activation does not as long as no input crosses zero (Remark 17). Such changes in several layers can be combined.
- For a layer whose units have $k$ inputs and a bias, the space of these changes has the dimension $\sum_j(k+1-\rho_j)$, a sum over the units. Here $\rho_j$ is the dimension of the span of the features on which the unit $j$ is active (Appendix, before Proposition 6).

## Limits

- The statements are about one network at one time and its outputs on a dataset. The paper does not say that a changed network trains in the same way.
- What is said here was read in version 1 on arXiv, of November 2026: the abstract, Sections 1 to 3 and the appendix on Proposition 6. The experiments were not read for this note.

> [!notation]
> - $\rho_j$ — the dimension of the span of the features on which the unit $j$ is active.
