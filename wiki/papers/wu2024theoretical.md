---
type: paper
title: "Theoretical Insights for Diffusion Guidance: A Case Study for Gaussian Mixture Models"
authors: [Yuchen Wu, Minshuo Chen, Zihao Li, Mengdi Wang, Yuting Wei]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning, PMLR 235:53291-53327 (ICML 2024)"
arxiv: "2403.01639"
summary: For diffusion guidance on Gaussian mixture models with a shared covariance, proves that guidance raises classification confidence and lowers the differential entropy of the DDIM output distribution.
review: draft
---

## What it shows

- Sets up a Gaussian mixture data distribution with one shared covariance for all components (Eq. 1.1), and derives DDIM and DDPM guided processes using exact scores and then approximate classifier-free guidance (Section 2.4, Eqs. 2.5--2.10).
- Under an isotropic common covariance and near-orthogonal component mean offsets (Assumption 3.1), proves that guidance does not decrease the posterior probability of the guided class along the DDIM trajectory and gives quantitative lower bounds (Theorems 3.3 and 3.6), with analogous almost-sure results for DDPM (Theorems 3.7--3.8).
- Proves that for the continuous-time DDIM process the differential entropy of the guided output is at most that of the unguided output when the initial entropies are ordered, and extends the statement to sufficiently small discretization steps (Theorems 4.2 and 5.2).
- Shows in a aligned three-component symmetric Gaussian mixture a discretization-dependent phase transition in which strong guidance pushes center-component mass toward the side components (Proposition 6.1).

## Limits

The diversity result is a statement about differential entropy and confidence in the class label, not about the relative masses of several modes within one conditioning class: each class corresponds to one Gaussian component, and all components share one covariance matrix. The entropy guarantee for DDPM is not proved, and the discrete-time DDIM statement needs step-size conditions. The phase-transition example uses a shared covariance and discretization artifact, so it does not isolate the effect of mode width.
