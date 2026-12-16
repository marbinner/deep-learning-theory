---
type: paper
title: "Spectral Entropy Collapse as a Phase Transition in Delayed Generalisation: An Interventional and Predictive Framework for Grokking"
authors: [Truong Xuan Khanh, Truong Quynh Hoa, Luu Duc Trung, Phan Thanh Duc]
year: 2026
venue: "arXiv preprint"
arxiv: "2604.13123"
summary: Tracks normalised spectral entropy of representations on modular arithmetic, reports that it collapses before grokking, and fits a power law forecasting the remaining delay.
review: draft
---

## What it shows

> [!notation]
> - $\tilde H$ — the normalised spectral entropy of the penultimate-layer representation covariance matrix.
> - $\Delta$ — the difference operator, as in the remaining time $\Delta T$.
> - $T$ — a training step count.
> - $C$ — a fitted constant, with subscripts $1$ and $2$.
> - $\gamma$ — the exponent of the power-law predictor.

- Defines the normalised spectral entropy $\tilde H(t)$ of the penultimate-layer representation covariance matrix and reports that it crosses a threshold near $0.609$ before test accuracy rises on modular addition, multiplication and subtraction, with a mean lead of 1,020 steps in 10 seeds (abstract and Section 5).
- Bridges representation entropy and the train-to-test delay with a representation-mixing intervention: mixing penultimate representations delays grokking by $+5{,}020$ steps ($p=0.044$) and a norm-matched control delays it by $+8{,}304$ steps ($p=5\times10^{-5}$), while entropic collapse is measured with a fixed training-set probe (Sections 5–6).
- Fits the remaining time to grokking from the entropy gap, $\Delta T(t)=C_1(\tilde H(t)-\tilde H^\star)^\gamma+C_2$, reporting $R^2=0.543$, $\gamma=1.65$, online MAPE 4.1% and a mean advance warning of 12,370 steps; leave-one-out fits on held-out seeds give 3.21% final-step MAPE (Abstract; Section 8, Corollary 1 and Figure 6).
- Reports that the entropy threshold is task-specific: it is about 0.589–0.605 across the three modular operations and 0.655 for $S_5$ permutation composition (Section 9).

## Limits

The entropy measurements are taken after the model has nearly fitted the training set (Phase II begins at training accuracy at least 0.95), not before interpolation, and the forecasting relation is fitted from pre-grokking trajectories and holds $\tilde H^\star$ and the power-law constants fixed for a setting. The paper says the threshold is not universal across architectures or tasks and that the power-law fit explains about half the delay variance, with a predictive interval near $\pm6{,}000$ steps; it also says energy collapse is not a first-principles derivation of the threshold. The reported predictor is for trajectories already in the post-memorisation plateau, not for a new arithmetic task from measurements before interpolation without fitting a new law.
