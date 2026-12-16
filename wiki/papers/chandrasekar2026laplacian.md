---
type: paper
title: "The Laplacian Keyboard: Beyond the Linear Span"
authors: [Siddarth Chandrasekar, Marlos C. Machado]
year: 2026
venue: "arXiv preprint"
arxiv: "2602.07730"
summary: "Uses graph Laplacian eigenvectors as a state feature basis, bounds the value error of a truncated basis, and composes learned options to go beyond its span."
review: draft
---

## What it shows

- Defines a Laplacian representation from the first eigenvectors of the graph Laplacian induced by a fixed policy and a reward approximation by projection onto those eigenvectors (Section 3 and Appendix B.1.2).
- Proves that for a reward of bounded graph total variation, the optimal value function of its reconstruction from the first eigenvectors differs from the true optimal value function by at most the total variation divided by one minus the discount and the square root of the first excluded eigenvalue (Section 3, Theorem 3.1; Appendix B.2).
- Introduces the Laplacian Keyboard, which trains a Universal Successor Feature Approximator over the Laplacian basis and a meta-policy that sequences option policies beyond the linear span (Section 4).
- Reports experiments on DeepMind Control locomotion tasks, comparing the Laplacian basis with forward-backward representations and the keyboard with flat agents and the Option Keyboard Basis (Sections 5 and 6).

## Limits

The value error bound is governed by the first excluded Laplacian eigenvalue and the smoothness of the reward, so any fixed truncated basis leaves some rewards outside its span. In the experiments, the meta-policy's recovery of the zero-shot solution is not guaranteed within the downstream budget, and options terminate after a fixed horizon rather than a learned termination condition.
