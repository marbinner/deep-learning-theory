---
type: paper
title: "Local Identifiability of $l_1$-minimization Dictionary Learning: a Sufficient and Almost Necessary Condition"
authors: [Siqi Wu, Bin Yu]
year: 2016
venue: "arXiv preprint"
arxiv: "1505.04363"
summary: "Gives a sufficient and almost necessary condition on the Gram matrix of a complete reference dictionary with noiseless SG(s) or BG(p) signals, for it to be a local minimum of the expected ℓ1 objective, with finite-sample versions."
review: draft
---

## What it shows

- For a complete (square, invertible, unit-norm-atom) reference dictionary and noiseless signals that are random linear combinations of its columns, the reference dictionary is [[Local identifiability|locally identifiable]] (a local minimum of the expected objective) when the largest row of its Gram matrix without its diagonal entry, measured in the dual of the $\ell_s$ norm, is below an explicit threshold; the condition covers both exactly sparse and Bernoulli-Gaussian coefficient models.
- The condition is almost necessary: if the reverse strict inequality holds, then the reference dictionary is not locally identifiable, and it is not locally identifiable at all when $s = K$ or $p = 1$.
- For a complete dictionary whose atoms have pairwise inner products bounded by some $\mu \in [0, 1)$, local identifiability holds even when the coefficient vector has up to $O(\mu^{-2})$ non-zeros on average; this improves the sufficient condition of Gribonval and Schnass (2010), which demands $K = O(\mu^{-2})$ atoms, and for overcomplete dictionaries that of Geng et al. (2011), which require $s = O(\mu^{-1})$, where the authors conjecture $O(\mu^{-2})$ to be optimal too.
- The population results translate to the finite-sample case with high probability: for a fixed sparsity level, $O(K \log K)$ signals suffice, and in general $O(K \log K / (s/K))$ for the $s$-sparse Gaussian model and $O(K \log K / p)$ for the Bernoulli($p$)-Gaussian model, where $K$ is the number of atoms of the dictionary, equal to the dimension of the signals by the completeness assumption (the source writes `$K$` for this count).

> [!notation]
> - $\mathbf{D}_0$ — the reference dictionary the signals are generated from, square and invertible with unit-norm columns.
> - $\mu$ — the bound on the absolute inner product between two distinct atoms of the dictionary.
> - $s$ — the number of non-zero coefficients of a signal in the exactly sparse model.

## Limits

- The reference dictionary is complete (square and full rank, Assumption I); overcomplete dictionaries are beyond the paper's scope, and the paper notes that linearly dependent atoms would make the problem effectively overcomplete.
- Signals are noiseless and generated exactly from the reference dictionary; no noise model is treated.
- Local identifiability means being a local minimum of the population objective; it says nothing about whether an algorithm finds that minimum, and the objective's sign-flip and permutation symmetries remain, so $\mathbf{D}_0$ is recovered only up to those.