---
type: paper
title: "Universal approximations of invariant maps by neural networks"
authors: ["Dmitry Yarotsky"]
year: 2022
venue: "Constructive Approximation 55, 407–474"
arxiv: "1804.10306"
doi: 10.1007/s00365-021-09546-1
summary: Proves that every continuous invariant or equivariant map between finite-dimensional representations of a compact group can be approximated uniformly on compact sets by networks that are themselves invariant or equivariant.
review: draft
---

## What it shows

- Proves that any continuous map that is invariant under a compact group can be approximated by invariant single-hidden-layer networks, obtained by averaging a one-hidden-layer network over the group (Proposition 2.1).
- Proves the equivariant counterpart: any continuous equivariant map between finite-dimensional representations of a compact group can be approximated by equivariant networks of the symmetrized form (Proposition 2.2).
- Gives an alternative construction from polynomial invariants (Section 2.2), and refines it by polarization (Section 2.3).
- Proves that for the group of translations of Euclidean space, a map is a limit point of convolutional networks if and only if it is equivariant and continuous in the norm topology (Theorem 3.1), and treats convolutional networks with pooling (Section 3.3) and charge-conserving networks (Section 4).

## Limits

- The approximation in Sections 2 and 3 is uniform on compact sets, not an average over a distribution, and the compact sets are those of the finite-dimensional representation space or of the space of square-integrable signals.
- The construction averages over the group, so for an infinite group each evaluation is an integral; the paper says that it can be approximated by sampling the group.
- The theorems say which maps the architecture can represent with the best weights; they say nothing about whether training finds those weights.
