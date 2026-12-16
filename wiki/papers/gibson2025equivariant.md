---
type: paper
title: "Equivariant neural networks and piecewise linear representation theory"
authors: ["Joel Gibson", "Daniel Tubbenhauer", "Geordie Williamson"]
year: 2025
venue: "Contemporary Mathematics 829, 157–192"
arxiv: "2408.00949"
doi: "10.1090/conm/829/16548"
summary: Decomposes the layers of an equivariant neural network into simple representations over the reals, shows that the ReLU gives piecewise linear equivariant maps between them, and reads the network as a filtration generalizing Fourier series.
review: draft
---

> [!notation]
> - $\mathbb{Z}$ — the integers: $\mathbb{Z}/2\mathbb{Z}$ is the two-element group of the sign flip, written as the integers modulo two.

## What it shows

- Reviews the representation theory an equivariant network needs over the reals: representations, subrepresentations, equivariant maps, simple representations, the Jordan–Hölder and Maschke decomposition into simple summands, and Schur's lemma over $\mathbb{R}$ (Section 2A).
- Shows that the rectified linear unit is not equivariant for the sign representation of $\mathbb{Z}/2\mathbb{Z}$ on $\mathbb{R}$ but is for the permutation representation on $\mathbb{R}^2$, and builds the piecewise linear analogue of representation theory around these examples (Sections 2H, Examples 2H.1 and 2H.2).
- Proves that the existence of a nonzero equivariant piecewise linear map between two simple real representations of a finite group is controlled by their kernels (Theorem 2H.3), and that for a piecewise linear activation that is not odd a representation carries an equivariant componentwise piecewise linear map exactly when it is equivalent to a permutation representation (Theorem 2E.7).
- Reads an equivariant network through the decomposition into simple representations: the paper decomposes the layers of an equivariant network into simple representations and reads the network as a filtration generalizing Fourier series (abstract, Section 1A).

## Limits

- The theory is stated for finite groups acting on finite-dimensional real vector spaces (Notation 2A.1); continuous groups and infinite-dimensional spaces are not treated.
- The decomposition results are about the function the network computes as a piecewise linear map, not about training: the paper says nothing about whether training finds an equivariant network or about sample complexity.
- The filtration is an interpretation tool for reading a trained network; the paper does not claim it changes what the network can represent.