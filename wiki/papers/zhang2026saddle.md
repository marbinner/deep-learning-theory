---
type: paper
title: "Saddle-to-Saddle Dynamics Explains A Simplicity Bias Across Neural Network Architectures"
authors: [Yedi Zhang, Andrew Saxe, Peter E. Latham]
year: 2026
venue: "International Conference on Learning Representations (ICLR) 2026"
arxiv: "2512.20607"
summary: "Explains staged simplicity bias across architectures by embedded fixed points, invariant manifolds and two timescale separations: between directions in linear networks, between units in quadratic ones."
review: draft
---

## What it shows

- Constructs, for a one-hidden-layer network of a general architecture, a set of fixed points of gradient flow on the training loss obtained by embedding a narrower network's fixed point (Theorem 1, Section 3), and shows these constructions give invariant manifolds: a relation between weights that gradient flow preserves (Theorem 3, Section 4). A network on an invariant manifold is effectively narrower than its width.
- In a two-layer network whose activation is linear in the first-layer weights, with small isotropic Gaussian initialization, the early dynamics is approximately a linear system in which each unit's weights are driven by the input-output correlation matrix (Equation 10), and the weights grow fastest along the top singular vectors of that matrix: when the projection on the top-$r$ singular directions reaches order one, the rest is small in the initialization scale almost surely (Theorem 4, Section 5.1). Subsequent plateaus are governed by the same system with the correlation matrix projected onto the remaining subspace (Equation 12).
- In a two-layer network whose activation is quadratic in the first-layer weights, distinct initial values of the units induce a timescale separation between units: when one unit reaches order one the rest are small in the initialization scale almost surely (Proposition 5, Section 5.2), so the network learns one unit at a time.
- Identifies two conditions for saddle-to-saddle dynamics: the escape path from saddles closely follows invariant manifolds with few additional effective units, and the initialization is close to an invariant manifold with fewer effective units than needed for zero loss; two-layer tanh networks violate the first and large isotropic random initialization the second (Section 7).
- Reports simulations in which the power-law exponent of the singular values of the input-output correlation matrix sets the length of the plateaus in linear networks, width does not (linear case) but does (quadratic case), and larger initialization shortens the plateaus (Section 6, Figure 2).

> [!notation]
> - $r$ — the multiplicity of the largest singular value of the input-output correlation matrix in the source's Theorem 4.

## Limits

The dynamics analysis is for two-layer networks; the fixed-point and invariant-manifold constructions apply to the general one-hidden-layer class of Equation 1, but a general treatment of deep network dynamics is beyond the paper's scope (Section 7). The linear-case statement is about the early phase near the origin and about the projected system at later saddles; it does not solve the full gradient flow. The order of learning in the linear case is given by the singular values of the empirical input-output correlation matrix (the source writes it `\Sigma_{yz}`), not by a whitened covariance; the paper does not state a result for a general population input covariance of the kind [[kunin2025alternating]] conjectures about. The quadratic-case statement assumes the input-output moment matrix `\Sigma_{yZ}` (the source's symbol) symmetric with both positive and negative eigenvalues (Proposition 5).