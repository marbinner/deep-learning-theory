---
type: paper
title: "Understanding and Learning Prediction Targets in Diffusion Models"
authors: [Qing Jin, Chaoyang Wang]
year: 2026
venue: "arXiv preprint"
arxiv: "2601.21419"
summary: "Analyzes how data geometry, time sampling and loss weighting determine the optimal generalized prediction target in a linear diffusion model."
review: draft
---

## What it shows

- For a single linear layer fitted on intrinsically d-dimensional whitened data embedded in ambient dimension D, prediction errors in different target spaces are related by a timestep-dependent scaling factor kappa, which acts as an effective loss weighting (Section 3.1 and Appendix A).
- The equilibrium of the linear model's learning dynamics decomposes the optimal loss into an intra-manifold contribution and a perpendicular ambient-space contribution (Theorem 3.1).
- With the time-linear schedule, uniform time sampling, unit loss scaling and the generalized target blending clean data and noise by a parameter k, the optimal loss is minimized at k equal to D over D plus d (Theorem 3.2).
- Time conditioning, time sampling and loss weighting changes modify the optimum, and the proposed k-Diff parameterization learns k from data and outperforms fixed targets in the reported experiments (Sections 4–5).

## Limits

- The closed form k equal to D over D plus d depends on the paper's linear single-layer model, whitened subspace data, time-shared linear denoiser, uniform time sampling and unit loss scaling.
- The analysis solves for the optimum of a population squared loss over a linear weight matrix; it does not prescribe or analyze the prediction after a finite number of gradient updates on a finite batch.
- The findings about real data geometry and learned k are experimental and do not establish a general finite-sample equivalence theorem.
