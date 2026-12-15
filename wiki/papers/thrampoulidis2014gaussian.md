---
type: paper
title: "The Gaussian min-max theorem in the Presence of Convexity"
authors: [Christos Thrampoulidis, Samet Oymak, Babak Hassibi]
year: 2014
venue: "arXiv preprint arXiv:1408.4837"
arxiv: "1408.4837"
summary: Proves the convex Gaussian min-max theorem, which compares the optimal value and solution norm of a primary min-max optimization with a simpler auxiliary one.
review: draft
---

## What it shows

- Defines a sequence of primary optimization (PO) problems and auxiliary optimization (AO) problems indexed by an i.i.d. standard Gaussian matrix and two i.i.d. standard Gaussian vectors.
- Proves the convex Gaussian min-max theorem (Theorem II.1): a lower-tail comparison between the random optimal values of the PO and AO, a two-sided comparison when the domains are convex and the coupling is convex-concave, and convergence in probability of the norm of the PO minimizer when the AO value converges and the AO has a quadratic growth condition.
- Applies the theorem to convex optimization algorithms for noisy signal recovery, obtaining sharp asymptotic predictions of their squared error from the corresponding AO.

## Limits

The comparison is for Gaussian matrices and requires the primary problem to be expressible as a min-max problem with compact domains; the sharpest conclusion requires convexity, a regularizing quadratic growth condition for the AO, and a limit of the AO.

The paper gives no general rate at which the PO and AO values approach one another at finite dimensions.
