---
type: paper
title: "Understanding Mode Collapse in Diffusion Models under Classifier-Free Guidance"
authors: [Daniel Pfrommer, Chenyang Yuan, Frank Permenter, Ali Jadbabaie]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.33719"
summary: Solves the guided flow for a common-radius Gaussian-mixture conditional and single-Gaussian unconditional, showing a reweighting concentrated at the zero-initial-noise sample and bounded mode collapse.
review: draft
---

## What it shows

- Models the conditional distribution for a fixed class as a Gaussian mixture with one shared covariance matrix and means at equal Mahalanobis radius from a center, and the unconditional distribution as the single Gaussian with that center and covariance (Definitions 3.1 and 3.2).
- Derives the guided velocity and the unique guided density as a scaled Gaussian mixture multiplied by a reweighting function, which is maximized at the guided endpoint of zero initial noise and decays at infinity (Theorem 3.4).
- Gives explicit one-dimensional closed forms (Corollary 3.5) and bounds showing that concentration around the guided endpoint of zero initial noise has a guidance-independent lower bound in the shared metric (Theorem 3.7).
- Reports on FLUX-Klein-9B and Stable Diffusion 1.5 that image samples follow the predicted component-specific magnification, left-skewed within-cluster projections, and increased share of samples in the mode exhibited by the zero-initial-noise sample as guidance grows, with some diversity remaining (Section 4, Figures 5--8).

## Limits

All mixture components share one covariance matrix and lie at one common Mahalanobis radius from the center, so the model does not contain modes of different widths; the authors state in Appendix B that sharing the covariance matrix between unconditional and conditional components is an unrealistic assumption and leave a more general class of distributions to future work. The experiments identify modes with clustering or a vision-language model and do not measure the width of each mode, and the analysis assumes the learned flow matches the exact flow of the modeled distributions.
