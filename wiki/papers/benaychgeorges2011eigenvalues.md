---
type: paper
title: "The eigenvalues and eigenvectors of finite, low rank perturbations of large random matrices"
authors:
  - Florent Benaych-Georges
  - Raj Rao Nadakuditi
year: 2011
venue: Advances in Mathematics
arxiv: "0910.2120"
doi: 10.1016/j.aim.2011.02.007
summary: Proves where a finite-rank perturbation of a large random matrix produces eigenvalues and eigenvectors outside the bulk, with the critical threshold of the BBP phase transition and the limiting overlap of the perturbed eigenvector.
review: draft
---

## What it shows

- For an additive perturbation $X_n + P_n$ of a random matrix $X_n$ by a fixed-rank matrix $P_n$, the extreme eigenvalues stay at the edge of the limiting spectrum below a critical perturbation strength and leave it above, with the limit written through the Cauchy transform of the limiting spectral measure (Theorem 2.1).
- The eigenvector associated with a separated eigenvalue has a limiting squared projection onto the perturbing eigenspace, and the projection tends to zero at and below the threshold (Theorems 2.2 and 2.3).
- For a multiplicative perturbation $X_n(I_n + P_n)$ of a Wishart matrix, Section 3.2 computes the transforms explicitly: a spike of population eigenvalue $\rho$ produces a sample eigenvalue outside the bulk only when $|\rho - 1| > \sqrt{c}$, and otherwise its sample eigenvalue converges to the bulk edge $b$. The limiting eigenvector overlap is $(1 - c/(\rho-1)^2)/(1 + c/(\rho-1))$ for the symmetric square root of $I_n + P_n$.

> [!notation]
> - $P_n$ — the fixed-rank perturbation matrix, with non-zero eigenvalues $\rho_j - 1$.
> - $\rho$ — a population eigenvalue of the spiked covariance; the source writes it `l`, and $l=\theta+1$.
> - $c$ — the aspect ratio of the Wishart matrix, the source's `c`; it is the wiki's $\gamma$.
> - $\gamma$ — the aspect ratio, the wiki's symbol for the limit of $p/n$.

## Limits

- The displayed Wishart formulas in Section 3.2 are worked out for $c < 1$, the case in which the sample covariance has no atom at zero.
- The perturbation has fixed rank as the dimension grows, and the eigenvalues of $P_n$ are fixed; a spike whose strength vanishes or grows with the dimension is outside the theorem.
- The result is about the limiting eigenvalues and eigenvectors, not their fluctuations or a finite sample.
