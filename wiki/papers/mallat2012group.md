---
type: paper
title: "Group Invariant Scattering"
authors: ["Stéphane Mallat"]
year: 2012
venue: "Communications on Pure and Applied Mathematics, 65(10), 1331-1398"
arxiv: "1101.2286"
doi: 10.1002/cpa.21413
summary: Defines the scattering propagator and windowed scattering transform, proves energy conservation, translation invariance and Lipschitz continuity to deformations, and extends it to compact Lie groups.
review: draft
---

## What it shows

- A scattering propagator is a path-ordered product of wavelet convolutions and modulus operators; a windowed scattering transform averages it with a low-pass window (Definitions 2.2 to 2.4).
- For an admissible wavelet the windowed scattering transform preserves the signal norm, and the energy of the deepest layer goes to zero as the path length grows (Theorem 2.6).
- The windowed scattering distance is non-increasing with the window scale and converges to a translation invariant distance as the scale goes to infinity (Proposition 2.9 and Theorem 2.10).
- The windowed scattering transform is Lipschitz continuous to the action of diffeomorphisms, with a bound proportional to the deformation gradient and the displacement (Theorem 2.12 and Corollary 2.15).
- The construction extends to compact Lie groups, and combining translation and rotation scattering gives a representation invariant to both (Section 5).

## Limits

The results are for square-integrable signals and a wavelet filter bank that satisfies an admissibility condition; the deformation bound is stated under a bound on the gradient of the displacement field. The paper is an analysis of the transform, not an empirical study of trained networks. A sufficient condition for convergence to the translation invariant scattering is given and a stronger convergence is left as a conjecture (Conjecture 3.8).
