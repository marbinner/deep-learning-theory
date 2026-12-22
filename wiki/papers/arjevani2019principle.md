---
type: paper
title: "On the Principle of Least Symmetry Breaking in Shallow ReLU Models"
authors: [Yossi Arjevani, Michael Field]
year: 2019
venue: "arXiv preprint"
arxiv: "1912.11939"
summary: "Finds that the spurious minima that SGD detects in two-layer ReLU networks lose as little as possible of the symmetry of the target weights."
review: draft
---

## What it shows

- Fits a two-layer ReLU network with the squared loss to labels from a target network. For standard Gaussian inputs the spurious local minima that SGD detects keep large subgroups of the symmetry of the target weights (abstract).
- Proposition 3: if a function is invariant under a closed group of orthogonal maps, its gradient commutes with the group, and a gradient flow that starts at points that a subgroup leaves fixed stays among them.
- Experiments with other input distributions, smooth activations and a few more layers agree with the principle (abstract).

## Limits

- Proposition 3 says nothing about the directions across the set of fixed points. The source points this out for the eigenvalues of the Hessian (Proposition 3, item 3).
- Outside Gaussian inputs the principle is an observation in experiments.
