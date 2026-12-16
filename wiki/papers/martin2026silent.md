---
type: paper
title: "Silent Alignment in Two-Layer Linear Networks: A High-Dimensional Perspective"
authors: [Simon Martin, Francis Bach, Giulio Biroli]
year: 2026
venue: arXiv preprint
arxiv: "2610.29864"
summary: Shows that in a two-layer linear network from a small random initialization the singular directions align with the data before the singular values grow, and that the singular values then escape along a spectral threshold.
review: draft
---

## What it shows

- In a two-layer linear network trained by gradient flow on the squared loss with whitened inputs, isotropic imbalance at initialization and a vanishing initialization scale, the singular directions of the prediction align with those of the input-output cross-moment matrix on an order-one timescale, while its singular values and the loss remain at their initial values (Proposition 7, Theorem 8, Section 5.1).
- In finite dimension, the top-k singular subspace of the prediction converges to the top-k singular subspace of the cross-moment matrix at rate `O(e^{-2(sigma_k - sigma_{k+1}) t})` after taking the initialization scale to zero, so the gap between consecutive singular values sets the alignment timescale (Theorem 10(i), Section 5.1.3).
- On the logarithmic timescale `t = s log(rho^{-1})`, the prediction converges to the truncation of the cross-moment matrix above the threshold `x_s = (2s)^{-1}`: the mode with singular value `sigma_i` is switched on when `s > (2 sigma_i)^{-1}`, so the modes are learned from the largest singular value downwards (Theorem 11, Section 5.2.1).
- In the high-dimensional proportional regime, the isolated saddle-to-saddle transitions become a continuous spectral front (Theorems 12 and 13, Section 5.2), and the projector distance has an exponential bound when a fixed gap remains below the threshold and a power-law bound `O(t^{-1})` when the density at the threshold is positive (Theorem 10(ii), Section 5.1.3).
- The analysis covers the alignment and learning phases together, and the source notes that with a general input covariance the trajectory depends on both the input covariance and the cross-moment matrix, so the spectrum need not fix the order of learning in advance (Section 6).

## Limits

The exact closed form needs whitened inputs, two layers and an initialization whose imbalance is proportional to the identity. The finite-dimensional saddle-to-saddle statement is for gradient flow in the limit of a vanishing initialization scale and gives no rate in that scale. In a general input covariance the paper says the spectral structure is lost and the learning order may depend on the trajectory itself; for deeper networks, how alignment and amplitude growth are ordered is left open (Section 6). The paper does not state a condition on two close singular values for initialization noise to reverse the order in which modes are learned.
