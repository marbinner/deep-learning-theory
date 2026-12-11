---
type: paper
title: "Sparse and Spurious: Dictionary Learning with Noise and Outliers"
authors: [Rémi Gribonval, Rodolphe Jenatton, Francis Bach]
year: 2015
venue: "IEEE Transactions on Information Theory 61(11):6298-6319"
arxiv: "1407.5155"
doi: 10.1109/tit.2015.2472522
summary: "Proves that the ℓ1-penalized sparse coding objective has a local minimum near the reference dictionary when signals are sparse combinations from a dictionary with small cumulative coherence, at finite sample size too."
review: draft
---

## What it shows

- For a dictionary $\mathbf{D}^{o}$ of unit-norm atoms and signals drawn as $k$-sparse combinations of it plus bounded noise, the sparse coding objective (per-signal infimum of a squared error plus an $\ell_1$ penalty on the coefficients) has, in the limit of infinitely many signals, a local minimum within a controlled Frobenius radius of $\mathbf{D}^{o}$, provided the cumulative coherence of $\mathbf{D}^{o}$ (see [[Cumulative coherence]]) is at most $1/4$, the sparsity $k$ is bounded in terms of the dimensions, the penalty is below a quarter of the smallest coefficient magnitude, and the noise is bounded relative to the coefficients and to the radius.
- The same conclusion holds at finite sample size with an explicit bound on the number of training samples in terms of the dimensions, the model parameters and the confidence level, and it is robust to outliers whose total energy is controlled relative to the number of inliers.
- For an orthonormal dictionary and no noise, the number of samples needed to reach any resolution is independent of the resolution: $n = \Omega(mp^3 + xp^2)$ suffices at confidence level $x$ for a local minimum within any radius.
- The paper studies the local identifiability of the whole equivalence class of $\mathbf{D}^{o}$ under sign flips and permutations, and proves that a local minimum of the objective lies within a controlled radius of that class.
- In the noiseless case the source deduces from Theorem 1 that the reference dictionary is an exact local minimum of the noiseless exact-recovery objective (minimum $\ell_1$ norm of coefficients that reproduce the data exactly), its Section III-A 2.

The cited arXiv identifier 1407.5155 is the preprint: its latest version (v4) is of 2015-08-22 and its first version is of 2014-07-19, a year older than the published paper this note cites; a reader who opens the identifier gets the preprint, whose first draft appeared under the title "Local stability and robustness of sparse dictionary learning in the presence of noise".

> [!notation]
> - $\mathbf{D}^{o}$ — the reference dictionary the signals are generated from.

## Limits

- The conditions rest on the cumulative coherence of the reference dictionary, which restricts the sparsity level more than the weaker restricted isometry property would; the paper says extending the analysis to rely only on the restricted isometry property is left open.
- The result guarantees a local minimum near $\mathbf{D}^{o}$, not that any algorithm finds it, and not that $\mathbf{D}^{o}$ is the only local minimum: spurious local minima away from $\mathbf{D}^{o}$ are not excluded.
- With noise, the achievable resolution is bounded below by a quantity proportional to the relative noise level; the sample complexity then scales as the inverse square of the resolution.
- Theorem 1's coefficient condition confines the overcompleteness to $p \lesssim m^2$ for the dictionaries it covers.