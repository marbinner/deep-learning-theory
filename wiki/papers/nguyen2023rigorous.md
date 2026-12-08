---
type: paper
title: "A rigorous framework for the mean field limit of multilayer neural networks"
authors: [Phan-Minh Nguyen, Huy Tuan Pham]
year: 2023
venue: Mathematical Statistics and Learning 6(3), 201–357
arxiv: "2001.11443"
doi: 10.4171/msl/42
summary: Builds a rigorous framework for the mean-field limit of multilayer networks, in which the limit is a system of ODEs, and proves quantitative closeness to SGD training.
review: draft
---

## What it shows

- Introduces a neuronal embedding: a non-evolving probability space from which networks of any width can be sampled, which makes the widths of all layers grow together.
- Describes the mean-field limit of a multilayer network by a system of ODEs rather than by a Wasserstein gradient flow (Sections 2 and 3).
- Proves that the SGD trajectory of a wide multilayer network stays close to the mean-field trajectory, with a quantitative bound in the smallest width and the step size (Theorem 15).
- Shows that independent and identically distributed initializations cause degeneracy in networks of at least four layers, and gives global convergence results for two-layer and three-layer networks and for multilayer networks with correlated initializations (Sections 5 to 8).

## Limits

The framework is stated under a set of regularity and initialization assumptions (Assumptions 1 to 5). The global convergence results require further assumptions on the initialization and on the loss.