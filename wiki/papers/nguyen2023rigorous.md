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

- Introduces a neuronal embedding: a non-evolving probability space from which networks of any width can be sampled, so that the mean-field limit can be described for networks of arbitrary widths.
- Describes the mean-field limit of a multilayer network by a system of ODEs whose solution exists and is unique (Sections 2 and 3), and departs from the Wasserstein gradient flow viewpoint of the two-layer case (Sections 1.2 and 9.1).
- Proves that the SGD trajectory of a wide multilayer network stays close to the mean-field trajectory, with a quantitative bound in the smallest width and the step size (Theorem 15).
- Shows that independent and identically distributed initializations cause degeneracy in networks of at least four layers (Section 5), and, under further assumptions on the initialization, on the activation and on the loss, global convergence for two-layer and three-layer fully-connected networks without biases and for multilayer networks with a correlated initialization (Sections 6 to 8).

## Limits

The framework is stated under a set of regularity and initialization assumptions (Assumptions 1 to 5). The global convergence results require further assumptions on the initialization and on the loss.