---
type: paper
title: "Optimal shrinkage of eigenvalues in the spiked covariance model"
authors:
  - David L. Donoho
  - Matan Gavish
  - Iain M. Johnstone
year: 2018
venue: The Annals of Statistics
arxiv: "1311.0851"
doi: 10.1214/17-AOS1601
summary: Defines the spiked covariance model in the proportional limit and derives, for a family of losses, the eigenvalue shrinker that is asymptotically optimal among orthogonally invariant estimators.
review: draft
---

## What it shows

- The spiked covariance model: Gaussian samples in $p$ dimensions with a population covariance whose eigenvalues are a fixed number of spikes $\rho_1 > \cdots > \rho_r \ge 1$ and whose remaining eigenvalues are $1$, in the limit $p/n \to \gamma \le 1$ (Section 1.1).
- The leading sample eigenvalue is biased upward, converging to $\rho + \gamma\rho/(\rho-1)$ above the threshold $\rho_+(\gamma) = 1 + \sqrt{\gamma}$ and to the bulk edge $(1+\sqrt{\gamma})^2$ below it; the sample eigenvector has a limiting squared overlap $c(\rho)^2 = (1 - \gamma/(\rho-1)^2)/(1 + \gamma/(\rho-1))$ above the threshold and zero below it (Section 1.1, Equations (1.2)–(1.6)).
- For each of 26 loss functions, there is a unique asymptotically admissible eigenvalue shrinker, and the paper gives its closed form for 18 of them (Theorem 1 and Section 6.4).

> [!notation]
> - $\rho_j$ — a population eigenvalue of the spiked covariance. The source writes it `\ell_j`.
> - $r$ — the number of spikes.
> - $\gamma$ — the aspect ratio, the limit of $p/n$.
> - $\rho_+$ — the BBP threshold, $1+\sqrt{\gamma}$.
> - $c(\rho)$ — the limiting cosine between the sample and population eigenvectors.

## Limits

- The proportional limit assumes $\gamma \le 1$, and the spikes are fixed as $n$ and $p$ grow.
- The optimal shrinkers are derived for orthogonally invariant estimators that act on the sample eigenvalues alone; they are asymptotic, and the paper does not give a finite-sample optimality guarantee.
- The model has one common noise level for the non-spiked directions, and Section 9 also treats a common variance $\sigma^2\ne 1$; it does not cover a bulk covariance that is not a multiple of the identity.
