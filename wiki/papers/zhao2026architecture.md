---
type: paper
title: "Architecture Induces Structural Invariant Manifolds of Neural Network Training Dynamics"
authors: [Jiajie Zhao, Tao Luo, Yaoyu Zhang]
year: 2026
venue: "Mathematical Models and Methods in Applied Sciences"
arxiv: "2510.09564"
summary: "Characterizes the sets of parameters that gradient flow never leaves whatever the data are, and proves that for generic two-layer networks all of them come from symmetries."
review: draft
---

## What it shows

- Defines structural invariant manifolds: sets of parameters that the gradient flow of an analytic network does not leave, whatever the data and the loss are. They are unions of orbits of the gradients of the output (Theorem 3.1).
- Symmetries of the output of the network give such sets as their fixed points (Theorem 4.1). For generic two-layer networks there are no others (Theorem 5.1).
- Section 6.2 argues in words that a start near such a set drifts away from it slowly. In an experiment with two hidden units that start nearly equal, the distance between them grows gradually and stays small for a large part of training (Figure 6).

## Limits

- The statement on starts near the set has no bound and no rate. The experiment has two hidden units and four training examples.
- The symmetries are those of the output of the network, not those that only the average loss has.
