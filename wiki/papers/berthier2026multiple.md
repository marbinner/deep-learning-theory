---
type: paper
title: "The Multiple Timescales of Gradient Descent on the Edge of Stability: A Perturbative Derivation of the Central Flow"
authors: [Raphaël Berthier]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.01034"
summary: Gives a formal, non-rigorous multiple-scales derivation of the central flow as the slow-timescale limit of gradient descent in a perturbative sharp-valley regime.
review: draft
---

## What it shows

- Assumes the loss splits into a valley part that defines a valley of minimizers and a small perturbation that drives motion along the valley (Section 2).
- Using the method of multiple scales in the regime where the small parameter tends to zero, derives the central flow as the leading-order slow-timescale dynamics: the gradient flow of the perturbation part constrained to the stable valley where the sharpness of the valley part is at most two over the step size (Results 3.1, 3.2 and 6.1).
- Identifies three timescales: a fast scale of oscillations along the sharpest direction, an intermediate scale of self-stabilization, and a slow scale of motion along the valley (Sections 1 and 4).
- Derives the self-stabilization system on the intermediate timescale, including the case of several eigenvalues at the edge of stability, and computes the slow drift of the fluctuation energy in a minimal example (Results 4.1, 4.4 and 6.1).

## Limits

- The derivation is formal rather than rigorous: it uses the method of multiple scales without proving convergence or bounding the remainder, and the author calls the results conjectures with strong supporting evidence (Sections 1 and 3).
- The analysis assumes the valley of minimizers of the valley part is a linear subspace, that the limiting trajectory stays inside the stable valley, and that the valley has positive curvature in the directions perpendicular to it (Sections 2 and 3).
- In the minimal example, the author notes that a perturbation across the valley can be necessary for the central flow prediction to hold, and gives an example where its absence breaks the prediction (Remark 4.3).
- The valley structure is a modeling assumption, and the author says why training losses have it is still largely open (Section 8).
