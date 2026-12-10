---
type: paper
title: "On Universal Equivariant Set Networks"
authors: ["Nimrod Segol", "Yaron Lipman"]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1910.02421"
summary: "Characterizes permutation-equivariant polynomial maps over sets and uses the characterization to prove that PointNet with one linear transmission layer is equivariant universal."
review: draft
---

## What it shows

- PointNet is not equivariant universal, while adding a single linear transmission layer makes it equivariant universal (Theorem 1, parts (i) and (ii)); with a ReLU activation the width needed is bounded by a formula in the input and output feature counts and the set size (part (iii)).
- Every permutation-equivariant polynomial map from sets of vectors to per-element outputs is a sum of per-element monomials weighted by invariant polynomials in the power-sum multi-symmetric polynomials (Theorem 2).
- DeepSets and PointNetSeg are equivariant universal as corollaries (Corollary 1).

## Limits

- Universality is defined on the unit cube of input matrices, with the sup norm over inputs, and is a statement about representability with suitable weights.
- The width bound of part (iii) is sufficient, not necessary; the paper's experiments use much smaller widths and say the question of tightness is open.
- The experiments on a knapsack problem, a squared norm and a graph eigenvector compare trained models and are not consequences of the theorems.
