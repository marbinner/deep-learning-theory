---
type: paper
title: "Repetita Iuvant: Data Repetition Allows SGD to Learn High-Dimensional Multi-Index Functions"
authors: [Luca Arnaboldi, Yatin Dandi, Florent Krzakala, Luca Pesce, Ludovic Stephan]
year: 2024
venue: "arXiv preprint"
arxiv: "2405.15459"
summary: Shows that processing each Gaussian example twice in a row lets a two-layer network learn polynomial multi-index targets in linear or log-squared steps, while sparse parities remain hard.
review: draft
---

## What it shows

- Studies a two-layer network trained on Gaussian inputs and a multi-index target with $k$ orthogonal directions, with the second layer drawn as random signs and held fixed, the correlation loss and single-sample updates (Section 2 and Assumptions 1-3).
- Defines the polynomial generative exponent $\ell_p^\star$ of a single-index target as the first Hermite degree visible after a polynomial transformation of the label (Definition 2), and its directional version and the minimal target subspace $U^\star$ for a multi-index target (Definition 3).
- Proves that single-sample spherical SGD that evaluates the loss and gradient twice on each fresh example recovers a single-index direction in $O(d)$ steps when $\ell_p^\star = 1$ and in $O(d\log^2 d)$ steps when $\ell_p^\star = 2$, under an analytic activation with non-vanishing derivative moments (Theorem 2, Assumptions 1-4).
- Proves that every polynomial single-index link has $\ell_p^\star \le 2$, and has $\ell_p^\star = 1$ whenever the polynomial is not even (Theorem 3). Thus the two-step update matches the near-linear sample complexity of polynomial single-index learning without label preprocessing.
- Extends the recovery guarantee to multi-index targets with a width proportional to the number of target directions, with a constant that depends on the failure probability: in $O(d)$ or $O(d\log^2 d)$ steps a positive proportion of hidden weights recovers the target subspace, and when $\ell_p^\star = 1$ their projections span the minimal subspace $U^\star$ (Theorem 4).
- Shows that a parity-like target, the sign of a product of $m$ coordinates, has information exponent and generative exponent both equal to $m$, so it remains hard even with data repetition (Proposition 6 and Section 4.2).
- In Section 4.2 the source reports simulations predicting that the staircase target $\mathrm{He}_2(z_1)+\operatorname{sign}(z_1z_2z_3)$, which it identifies as a CSQ staircase, is learned hierarchically in $O(d\log d)$ steps per stage. It identifies $\mathrm{He}_4(z_1)+\operatorname{sign}(z_1z_2z_3)$ as an SQ (grand) staircase, shows simulations in Figure 4, and anticipates that grand staircase functions can be learned efficiently by two-layer networks when data reuse is permitted.
- Reports numerical comparisons of one-pass SGD and the extra-gradient update on one-index and multi-index targets, including the staircase and symmetric examples (Section 3.3, Section 4.1 and Appendix D).

## Limits

- The theorems establish weak recovery of the target directions, not a bound on generalization error. The paper treats only the first layer; the second layer is frozen at a random-sign initialization.
- The results are asymptotic in the input dimension, for Gaussian inputs, a fixed number of target directions and a network width proportional to that number. The update is a particular extra-gradient step with its inner step size scaled as $1/d$, not standard multi-pass SGD over epochs.
- The source says it expects the same phenomenon for standard SGD across several epochs, but does not prove it; its experiments use finite $d$ and inspect alignment.

> [!notation]
> - $\ell_p^\star$ — the polynomial generative exponent of the target: the first Hermite degree visible after a polynomial transformation of the label.
> - $U^\star$ — the minimal target subspace not left hard after taking directional polynomial generative exponents.
> - $\mathrm{He}_k$ — the $k$-th Hermite polynomial.
> - $z$ — a standard Gaussian variable.
> - $\operatorname{sign}$ — the sign function, equal to $1$ on positive numbers and $-1$ on negative numbers.

## Remarks

- The source writes the number of hidden neurons as `p`, the number of target directions as `k`, and the batch size as `n_b`; this note reserves $m$ for the width and $p$ for the number of parameters.
- The arXiv record was first posted in 2024 and last updated in 2025; the paper states no venue.
