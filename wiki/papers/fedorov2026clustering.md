---
type: paper
title: "Clustering in Deep Stochastic Transformers"
authors:
  - Lev Fedorov
  - Michaël E. Sander
  - Romuald Elie
  - Pierre Marion
  - Mathieu Laurière
year: 2026
venue: arXiv preprint
arxiv: "2601.21942"
summary: "Studies deep transformers with diffusion-scaled residual connections, token-wise RMS normalization and random value matrices, showing that common noise prevents guaranteed collapse to one cluster."
review: draft
---

## What it shows

- Defines a deep transformer as repeated normalized residual updates with step size $1/\sqrt{L}$, token-wise RMS normalization and independent zero-mean bounded value matrices $V^{(l)}$ in each layer, omitting feed-forward layers and fixing key and query matrices (Section 3, Eq. (4) and Assumption 1).
- Proves that as the depth $L\to\infty$, the interpolated discrete dynamics converge to an interacting-particle diffusion on the sphere driven by one common matrix-valued Brownian motion, with an Itô drift term (Theorem 1, Eq. (6)).
- For two tokens with $Q^\top C = I_d$, proves a phase transition: either the tokens converge to one point or to antipodal points, with the antipodal event having positive probability exactly when $d - 2 < \cosh(2\beta)$ (Theorem 2, Assumption 2).
- For the two-token unnormalized scalar-noise hybrid model ($N=2$, $\mathsf{A}_{\beta}=\mathsf{A}^{\mathrm{U}}_{\beta}$, Assumption 2, limiting SDE (8)), proves that noise amplitude $\varepsilon$ separates guaranteed single-cluster convergence for $\varepsilon^2 < 2\mathrm{e}^{-\beta}$ from guaranteed antipodal convergence for $\varepsilon^2 > 2\mathrm{e}^{-\beta}$ (Proposition 1).
- Reports numerical simulations of the discrete dynamics confirming the phase boundary, showing antipodal structures persist for more than two tokens and that metastability is not observed in the stochastic dynamics for large $\beta$ (Sections 6 and Appendix D.2).

> [!notation]
> - $N$ — the number of tokens; the source writes `n`.
> - $V^{(l)}$ — the value matrix of layer $l$.
> - $\mathsf{A}_{\beta}^{\mathrm{U}}$ — the unnormalized attention map of the scalar-noise hybrid model.
> - $Q$ — the query matrix.
> - $C$ — the key matrix; the source writes `K`.
> - $\beta$ — the inverse temperature of the attention.
> - $\varepsilon$ — the noise amplitude of the hybrid model.

## Limits

The continuous-time limit freezes the query and key matrices and keeps only the randomness of the value matrices; feed-forward layers are omitted, and the two-token phase transition uses $Q^\top C = I_d$. The persistence and stability of antipodal configurations for more than two tokens is reported numerically and left open as a conjecture. The numerical comparison with the deterministic flow is limited to the parameter regimes shown and is not a theorem about convergence rates.
