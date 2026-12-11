---
type: paper
title: "Optimality and Sub-optimality of PCA I: Spiked Random Matrix Models"
authors:
  - Amelia Perry
  - Alexander S. Wein
  - Afonso S. Bandeira
  - Ankur Moitra
year: 2018
venue: The Annals of Statistics
arxiv: "1807.00891"
doi: 10.1214/17-AOS1625
summary: Studies the statistical limits of detecting and recovering a spike in spiked Wigner and Wishart models, showing when the spectral (PCA) threshold is optimal and when it is not.
review: draft
---

## What it shows

- A formal definition of the spiked Gaussian Wishart model, where the $n \times N$ sample matrix has columns drawn from $\mathcal{N}(0, I + \beta xx^\top)$ for a spike $x$ drawn from a prior, with $n/N \to \gamma$ (Definition 5.1).
- For the spherical prior, the PCA threshold is optimal: the spiked Wishart model is contiguous to the unspiked model for all $\gamma > \beta^2$, so no test distinguishes them below the spectral threshold, and the top eigenvalue detects the spike above it (Appendix N.1 and Section 5.1, from Theorem 5.7).
- For non-Gaussian Wigner models, PCA is sub-optimal for detection, and a pre-transformed variant reaches the optimal threshold (Theorem 4.8).
- For the Wishart model, the PCA threshold is optimal for positive spikes with natural priors, but for negative spikes and some priors an inefficient maximum-likelihood test succeeds below it (Section 5).

> [!notation]
> - $N$ — the number of samples, the source's `N`; the wiki writes it $n$, while the source's `n` is the input dimension $p$.
> - $\beta$ — the spike strength, the excess variance along the spike direction.
> - $\gamma$ — the aspect ratio, the limit of the input dimension over the sample count.

## Limits

- The lower bounds are asymptotic and are stated for a fixed prior on the spike, with the dimension and the sample count growing proportionally.
- The results concern detection and the threshold for recovery, not the estimation error of the top eigenvector above the threshold; the paper says that error is sub-optimal except for the spherical prior.
- The Gaussian Wishart model has an isotropic noise covariance, and the analysis does not cover a general bulk covariance.
