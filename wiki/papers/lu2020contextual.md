---
type: paper
title: "Contextual Stochastic Block Model: Sharp Thresholds and Contiguity"
authors:
  - Chen Lu
  - Subhabrata Sen
year: 2023
venue: "Journal of Machine Learning Research, 24(54), 1-34"
arxiv: "2011.09841"
summary: "Proves the cavity conjecture of the contextual stochastic block model for average degree above one: the threshold for detection and for weak recovery is lambda-squared plus mu-squared over gamma equal to one."
review: draft
---

## What it shows

- For the contextual stochastic block model with average degree $\nu > 1$, the detection threshold and the weak recovery threshold are both the value of $\psi^2 + \zeta^2/\gamma$ equal to one (Theorems 1 and 2): below it the planted model is mutually contiguous to the null model with no signal and weak recovery is impossible, and above it the two sequences of measures are mutually asymptotically singular and weak recovery is possible. The source writes the average degree `d` and the strengths `$\lambda$`, `$\mu$`; this wiki writes them $\nu$, $\psi$, $\zeta$ ([[Contextual stochastic block model (definition)]]).
- This settles, for every $\nu > 1$, the conjecture that [[deshpande2018contextual]] predicted by the cavity method and proved only for large average degree.
- In the contiguous regime the paper derives an expansion of the likelihood ratio in cycle statistics of the factor graph (Theorem 3), which identifies the statistics that distinguish the null from the alternative and suggests computationally feasible detection tests.
- The positive half of the weak recovery result builds an estimator by counting self-avoiding walks with covariate corrections (Section 5), adapting the walk-based method of the sparse stochastic block model to the contextual model.

> [!notation]
> - $\nu$ — the average degree of the graph; the source writes it `d`, which this wiki uses for the input dimension.
> - $\psi$ — the normalized degree separation, the planted signal in the graph; the source writes it `$\lambda$`, which this wiki uses for the strength of a penalty.
> - $\zeta$ — the covariate signal strength, the planted signal in the covariates; the source writes it `$\mu$`.
> - $\gamma$ — the limit of $n/p$: the ratio of the graph's vertices to the covariate dimension; the sources write $p/n \to 1/\gamma$ (deshpande2018contextual) and $n/p \to \gamma$ (lu2020contextual), the same limit.

## Limits

- The results are for the sparse regime $\nu > 1$ with the Gaussian covariates of [[deshpande2018contextual]]; the contiguity expansion is at fixed $\psi$, $\zeta$ in the contiguous phase.
- The estimator of the positive half is a walk-counting spectral estimator, proved to achieve weak recovery; the paper gives its running time, `n^{O(log n)/poly(delta)}`, improvable to `n^{poly(1/delta)}` by color coding (Remark 1), and makes no comparison with belief propagation in practice.