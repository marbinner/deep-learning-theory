---
type: paper
title: "On the Limitations of Representing Functions on Sets"
authors: ["Edward Wagstaff", "Fabian B. Fuchs", "Martin Engelcke", "Ingmar Posner", "Michael Osborne"]
year: 2019
venue: "International Conference on Machine Learning (ICML) 2019"
arxiv: "1901.09006"
summary: "Shows that a sum-decomposition of a permutation-invariant function with continuous maps needs a latent dimension at least the set size to represent every continuous function."
review: draft
---

## What it shows

- If the latent dimension is smaller than the set size, there are continuous permutation-invariant functions that are not continuously sum-decomposable through that latent space (Theorem 4.1). The proof shows that the map sending a set to the sum of its per-element features would otherwise be a continuous injection from a higher- into a lower-dimensional Euclidean space.
- A latent dimension equal to the set size is sufficient: a continuous permutation-invariant function on tuples of that size is continuously sum-decomposable through that latent space if and only if it is permutation invariant (Theorem 4.3), and this extends to sets of size at most the maximum (Theorem 4.4).
- The countable-universe decomposition of Zaheer et al. cannot in general be made continuous (Theorem 3.1), and on an uncountable universe some functions have no sum-decomposition at all (Theorem 3.3).
- The same lower bound holds when the sum is replaced by a maximum (Section B.6).

## Limits

- The lower bound is about exact representation of every continuous invariant function; particular functions, such as the mean, do have lower-dimensional decompositions (Section 4.1).
- The result is about representability, not about what training finds; the paper says a model with a large enough latent space may still fail to converge to the desired solution (Section 4.1).
- The experiments on median estimation illustrate the bound and are not a proof of it.
