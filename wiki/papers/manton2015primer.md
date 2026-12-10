---
type: paper
title: "A Primer on Reproducing Kernel Hilbert Spaces"
authors: ["Jonathan H. Manton", "Pierre-Olivier Amblard"]
year: 2015
venue: "Foundations and Trends in Signal Processing, 8(1-2), 1-126"
arxiv: "1408.0952"
doi: "10.1561/2000000050"
summary: A self-contained primer on reproducing kernel Hilbert spaces, from the finite-dimensional case to completions, interpolation, stochastic processes and kernel embeddings.
review: draft
---

## What it shows

- A reproducing kernel Hilbert space is a Hilbert space of functions on a set on which every evaluation functional is bounded, and its kernel is the function that represents evaluation at each point (Definitions 4.2.1 and 4.2.2).
- The correspondence between reproducing kernel Hilbert spaces and symmetric positive semi-definite functions is bijective: the kernel of a space is positive semi-definite, and every positive semi-definite function is the kernel of a unique space (Section 4.4).
- The kernel of a space is symmetric and pairs two of its sections by their values at the other point, and spaces are closed under restriction of the index set and under sums of kernels (Sections 4.4 and 4.6).
- When finitely many pointwise constraints can be met by a function in the space, the minimum-norm function that meets them exists and is a linear combination of the kernel evaluated at the constrained inputs (Section 6.1); the primer remarks that the representer theorem of statistical learning is a generalisation of this result.
- The representer theorem states that the optimizers of an empirical risk over a reproducing kernel Hilbert space lie in the span of the kernel evaluated at the training inputs (Section 9.1).
- For a continuous positive semi-definite function on the unit square, the Karhunen-Loève expansion gives eigenvalues and orthonormal eigenfunctions, which the primer identifies with Mercer's theorem (Section 7.3.1).
- The primer also covers the RKHS of a stochastic process through its covariance function, the embedding of probability measures, universal and characteristic kernels, and signal detection.

## Limits

- The primer is an exposition: several proofs, including that of the correspondence between kernels and spaces, are omitted and referred to Aronszajn and to textbooks (Section 4.4, Remark).
- It treats real-valued functions in the main development, with a short section on complex spaces and examples, and it does not develop statistical learning theory: the representer theorem is stated and reduced in a few lines, not developed into a theory of estimators.
- Its applications are drawn from signal processing and stochastic processes, not from the theory of neural networks.
