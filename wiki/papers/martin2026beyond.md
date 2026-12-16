---
type: paper
title: "Beyond the Manifold Hypothesis: Hybrid Spectral Parameterizations for Flow Matching"
authors: [Ségolène Martin, Anne Gagneux, Quentin Bertrand, Rémi Emonet, Mathurin Massias]
year: 2026
venue: "arXiv preprint"
arxiv: "2609.32432"
summary: "Shows that flow-matching parameterizations are algebraically equivalent under infinite capacity but differ through the source-data SNR and architectural information bottlenecks."
review: draft
---

## What it shows

- For the linear interpolation between a source sample and clean data, the ideal velocity, denoiser and noise estimator are algebraically related, and each of the nine prediction-loss pairs reduces to weighted regression onto the network's own output (Section 1 and Appendix A.1, Table 1).
- Rescaling the source distribution can reverse the performance ordering of source-noise, velocity and clean-data prediction, identifying the source–data signal-to-noise ratio as a driver of parameterization performance (Introduction, Figure 1, and Section 2).
- Spectral hybrid parameterizations adapt between source-noise and clean-data prediction across time and data-covariance directions and are optimal in a Gaussian-to-Gaussian model (Abstract and Section 3).
- Architectural compression changes which parameterization is easier to learn, with velocity prediction particularly sensitive to discarded directions (Abstract).

## Limits

- The algebraic equivalence and the nine-cell table are about the exact population regression objective with unrestricted representational capacity.
- The Gaussian optimality result is for Gaussian source and data; image experiments compare fixed and hybrid parameterizations rather than proving a finite-update equivalence theorem.
- The paper does not state a theorem about the same parameter vector or predictor after a fixed number of gradient steps on the same finite examples.
