---
type: paper
title: "Covering Number of Real Algebraic Varieties and Beyond: Improved Bounds and Applications"
authors: [Yifan Zhang, Joe Kileel]
year: 2025
venue: "Foundations of Computational Mathematics"
arxiv: "2311.05116"
summary: "Bounds the covering number of regular sets, including images of polynomial maps and real algebraic varieties, in terms of dimension and degree, and applies the bound to neural network generalization."
review: draft
---

## What it shows

- Defines regular sets by a quantitative condition on intersections with generic affine subspaces (Definition 2.1), which includes bounded algebraic varieties and images of polynomial maps; see [[Regular set]].
- Proves that a bounded regular set has a covering number bounded in terms of its dimension bound, the bound on the number of components of its slices, the ambient dimension, the ambient scale and the cover radius (Theorem 2.6); see [[Covering number of a regular set grows with its dimension and complexity]].
- The bound is asymptotically tight in the cover radius for smooth varieties of the given dimension, since covering numbers grow at least as the inverse radius to that dimension up to constants (Section 2.1).
- Applies the bound to low-rank tensors, polynomial optimization and sketching, and to generalization error bounds for rational and ReLU neural networks via polynomial approximation (Section 3).

## Limits

- The bound depends on the regularity parameters and the diameter scale, which must be computed or bounded for a specific model; it is not a distribution-dependent risk bound by itself.
- The dependence on the ambient dimension and the slice bound is not claimed optimal; the paper leaves open whether the ambient-dimension dependence can be improved for varieties whose dimension is much smaller than the ambient dimension (Conjecture 2.8 and discussion).
- The application to ReLU networks uses rational approximation and yields bounds up to logarithmic factors and constants rather than exact generalization rates.
