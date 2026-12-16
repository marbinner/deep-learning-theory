---
type: paper
title: "Learning Dynamics in Linear VAE: Posterior Collapse Threshold, Superfluous Latent Space Pitfalls, and Speedup with KL Annealing"
authors: [Yuma Ichikawa, Koji Hukushima]
year: 2023
arxiv: "2310.15440"
summary: "Proves that the macroscopic dynamics of a linear VAE converge to ODEs and finds a beta threshold above which posterior collapse is locally stable in the high-dimensional limit."
review: draft
---

## What it shows

- A linear VAE with Gaussian encoder and decoder trained by one-pass stochastic gradient descent on data from a Gaussian spiked covariance model, with a beta-weighted KL objective and L2 regularization (Section 3).
- Under assumptions (A.1)-(A.4), the macroscopic state of the trained parameters converges in the limit of large input dimension to a deterministic solution of ordinary differential equations (Theorem 4.2).
- In the model-matched case with one latent coordinate and one generative factor, the fixed point is locally stable with nonzero latent alignment below a threshold on the KL weight (the signal strength plus the noise variance) and collapses to zero with generalization error equal to the signal strength above it; the threshold is marginal (Theorem 5.1). The paper reads this as collapse becoming inevitable beyond the threshold regardless of training time (Section 5.2).

> [!notation]
> - $\beta$ — the weight of the KL term in the objective.
> - $\rho$ — the signal strength of the data.
- In the model-mismatched case with two latent coordinates and one generative factor, the collapse threshold is the same; a superfluous latent coordinate overfits background noise when $\beta<\eta$, and the generalization error is minimized at $\beta=\eta$ (Theorem 5.3).
- Monotonic or hyperbolic-tangent KL annealing can accelerate convergence to the same steady state, with an optimal annealing rate and a slow-convergence condition (Theorem 5.4 and Section 5.3).

## Limits

The analysis is for a linear VAE trained by one-pass SGD in the small learning-rate limit with L2 regularization absent, in the large input-dimension limit, and for one or two latent coordinates with one generative factor. It studies a generalization error measuring recovery of the signal direction, not held-out marginal likelihood of a deep nonlinear decoder. The source lists as limitations that its analysis is based on one-pass SGD and that real-world data generation and VAEs are more complex than its model, and reports finite-dimensional numerical experiments as a check of the theory (Section 6 and Section 5).
