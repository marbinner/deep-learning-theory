---
type: paper
title: "Pure and Spurious Critical Points: a Geometric Study of Linear Networks"
authors: [Matthew Trager, Kathlén Kohn, Joan Bruna]
year: 2020
venue: "International Conference on Learning Representations (ICLR) 2020"
arxiv: "1910.01671"
summary: "Separates critical points of a network's loss that reflect the functional space from those created by the parameterization, and classifies both for linear networks using determinantal varieties."
review: draft
---

## What it shows

- A critical parameter is pure if the function it represents is critical for the loss restricted to the functional space, and spurious otherwise (Definition 1); see [[Pure and spurious critical points]].
- For a deep linear network the functional space is the determinantal variety of matrices of rank at most the smallest layer width (Section 2.2).
- The matrix multiplication map has maximal rank at a parameter exactly when the product has maximal possible rank in the non-filling case, or under the stated rank condition across layers in the filling case (Theorem 4); the number of path-connected components of a fiber over a maximal-rank matrix is a power of two determined by the layers of minimal width (Theorem 5).
- For any smooth convex function on the composite matrix, every non-global local minimum of the network's loss is pure and has maximal possible rank; in particular the network has non-global local minima exactly when the function restricted to the determinantal variety does (Proposition 10). See [[Non-global local minima of a linear network with a smooth convex loss are pure]].
- For the Euclidean distance to a generic matrix, the restriction to the determinantal variety has exactly a binomial number of critical points with explicit Morse index, and one local and global minimum (Theorem 12); other quadratic losses can have more complex landscapes (Example 13).

## Limits

- The geometric classification is carried out for linear networks (no activation), over real matrices, and for smooth losses; it does not directly apply to polynomial networks of degree greater than one.
- The count of critical points in Theorem 12 is for generic data with pairwise distinct positive singular values; the paper notes that a linear perturbation of the Euclidean loss changes the landscape (Example 13).
- The result classifies critical points and their types but does not analyze gradient descent dynamics beyond its landscape implications.
