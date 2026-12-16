---
type: paper
title: "Stage-wise Dynamics of Classifier-Free Guidance in Diffusion Models"
authors: [Cheng Jin, Qitan Shi, Yuantao Gu]
year: 2026
venue: "International Conference on Learning Representations 2026 (ICLR 2026)"
arxiv: "2509.22007"
summary: Analyzes classifier-free guidance when the conditional distribution is a Gaussian mixture with one shared variance, finding early direction shift, guidance-neutral mode separation, and late within-mode concentration.
review: draft
---

## What it shows

- Assumes an unconditional standard Gaussian, a conditional Gaussian mixture with one shared isotropic variance, and a linear-decay Gaussian noise schedule (Assumption 3.1), then shows early guidance pulls trajectories toward the scaled class-weighted mean (Theorem 3.2, Proposition 3.4).
- Proves that in a two-component equal-variance Gaussian mixture whose component means have equal norm and whose weaker component has the smaller weight, the weaker mode keeps a guidance-independent basin of attraction for every guidance weight, and interprets the loss of weaker modes as an initialization bias from the early stage (Theorem 3.3 and its interpretation).
- Proves stronger within-mode contraction of pairs of trajectories under guidance than under the conditional flow (Theorem 3.5), and reports experiments with constant and time-varying guidance schedules on text-to-image diffusion models (Section 4).

## Limits

The mixture components share one isotropic variance, so the analysis does not compare modes of different widths. Some results are conditional on mild assumptions stated in the proofs rather than in the theorem statements, and the experiments use image prompts and diversity metrics rather than measuring the probability mass of each mode within a conditioning class. The time-varying schedule is evaluated empirically, not proved to preserve the baseline distribution in general.
