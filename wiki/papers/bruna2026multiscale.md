---
type: paper
title: "The Multiscale Single-Index Model: A Stylized Model for Hierarchical Feature Learning"
authors: ["Joan Bruna"]
year: 2026
venue: "arXiv preprint"
arxiv: "2607.03347"
summary: Shows that online SGD on the correlation loss, with all layers trained together, recovers every filter of a target built in any fixed number of levels, and that two-layer networks of polynomial width cannot approximate it well.
review: draft
---

## What it shows

- States the multiscale single-index model for any number of levels: a Gaussian input is reduced level by level, each level applying one shared filter and an activation to patches that do not overlap (Section 2.1, Eq. (1)). The paper credits the model to [[oymak2018end]].
- Expands the part of the target that is linear in the input: a leading tensor that is the outer product of the planted filters, and a finite number of correction terms of rank one whose size falls by a power of the inverse square root of the patch size at each order (Theorem 3.1).
- Shows that a spectral method, which unfolds the empirical tensor into a matrix and takes singular vectors, recovers every filter up to its sign when the number of samples is much larger than the patch size to the power of half the number of levels, rounded up, times a logarithm (Theorem 3.8 and Corollary 3.12).
- Proves a lower bound on approximation: a two-layer network whose width is below a power of the patch size misses a constant part of the target's energy in the high Hermite degrees, and the power grows as the error allowed falls, under a condition that rules out cancellations and a condition on the tail of the energy (Theorem 4.18 and Corollary 4.20).
- Proves that online spherical SGD on the correlation between student and target, with the filters of all levels trained together, recovers every filter from a number of samples of the order of the patch size to the power of the number of levels minus one, up to logarithms, from a favourable start (Theorem 6.1).
- Compares the correlation loss with the squared loss in simulations with two, three and four levels: the squared loss recovers the filters in fewer of the runs beyond two levels (Section 7, Figure 2 and Table 1).

## Limits

- The number of levels is fixed while the patch size tends to infinity. The paper names the opposite regime, a fixed patch size and a growing depth, as open (Section 8).
- The favourable start has constant probability only once the initial overlaps have the right signs (Corollary 6.22). In the simulations the signs are made right at the start, and even so only about half of the runs with four levels succeed on the correlation loss (Section 7 and Table 1).
- The student has the architecture of the target, with one filter per level and a stride equal to the filter length. The paper calls this separation of scales an important limitation (Section 8).
- The lower bound for two-layer networks is about approximation at a fixed error in high dimension, not about training. Its condition against cancellations is an assumption, and is not checked for a named activation (Assumptions 4.15 and 4.19, and the remark after Corollary 4.20).
- The analysis of the squared loss beyond two levels is a comparison of orders of magnitude, not a theorem (Section 2.2, Remark 6.26 and Section 7).
