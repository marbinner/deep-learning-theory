---
type: paper
title: "Estimation in High Dimensions: A Geometric Perspective"
authors: ["Roman Vershynin"]
year: 2015
venue: "Sampling Theory, a Renaissance, Applied and Numerical Harmonic Analysis, Birkhäuser, Basel, pp. 3–66"
arxiv: "1405.5103"
doi: 10.1007/978-3-319-19749-4_1
summary: A tutorial on high-dimensional estimation that first develops the geometry of high-dimensional convex sets, including concentration of volume and mean width, and then applies it to estimation with constraints.
review: draft
---

## What it shows

- The bulk of an isotropic convex body lies in a thin shell around the sphere of radius $\sqrt d$, where $d$ is the dimension, and the outliers carry exponentially small volume (Theorem 3.2, Section 3.2).
- Dvoretzky's theorem: a random section of an origin-symmetric convex body of dimension of order $\log d$ is round with high probability (Theorem 3.3, Section 3.3).
- The Gaussian mean width of a set is defined and used as the single geometric quantity that controls the diameter of its random sections (Definition 3.4 and Theorem 3.12, Sections 3.5 and 3.6).
- Estimation from linear, noisy linear, single-bit and general non-linear observations is bounded by that geometry (Sections 4 to 13).

## Limits

The chapter is a tutorial, not a survey: it states the convex-geometry results it needs and cites their proofs elsewhere, and it does not attempt to cover high-dimensional inference beyond the geometric framework. It is about estimation with constraints, not about the training of neural networks; nothing in it is a statement about a network's parameters.
