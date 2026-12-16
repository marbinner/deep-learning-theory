---
type: paper
title: "Singular leaning coefficients and efficiency in learning theory"
authors: [Miki Aoyagi]
year: 2025
venue: arXiv preprint
arxiv: "2501.12747"
summary: Computes the learning coefficients and their orders for deep linear networks with thresholds and three-layer ReLU networks with Gaussian noise, and extends the calculation to softmax outputs.
review: draft
---

## What it shows

- Identifies the learning coefficient $\lambda(w_0)$ with the real log canonical threshold of the average error function at an optimal parameter, and defines its order $\theta(w_0)$ as the number of exceptional coordinates attaining the threshold (Theorem 1, Definition 2).
- States that the Kullback-Leibler divergence of the Bayesian marginal distribution from the truth equals the leading divergence term at the true density plus $\lambda(w_0)\log n - (\theta(w_0)-1)\log\log n + O_p(1)$ (Section 2).
- For an $L$-layer multiple-output linear network with thresholds, Gaussian noise and a realizable linear truth whose product has rank $r$, defines $\lambda(H^{(1)},\dots,H^{(L+1)},r)$ and $\theta(H^{(1)},\dots,H^{(L+1)},r)$ in terms of the layer widths $H^{(1)},\dots,H^{(L+1)}$ and $r$, and proves that the network's learning coefficient is $H^{(1)}/2+\lambda(H^{(1)},\dots,H^{(L+1)},r)$ with order $\theta(H^{(1)},\dots,H^{(L+1)},r)$ (Definition 4, Theorem 4). Remark 1 simplifies the coefficient when some layer has width $r$.
- For a three-layer ReLU network with one hidden layer, segments the input space by the activation pattern of the hidden units and expresses the learning coefficient and its order as sums of the linear-network quantities over the active groups (Theorem 5, Theorem 6).
- Reduces the softmax output model to differences of logits, so the same threshold calculations apply (Theorem 7).

> [!notation]
> - $r$ — the rank of the true linear product matrix.

## Limits

The calculations are at fixed finite layer widths. The paper assumes a realizable linear target and a smooth compactly supported prior positive at an optimal parameter; it discusses the sample-size asymptotics at fixed finite widths (Section 2), but not uniform bounds as widths grow or the regime in which width grows with the sample size. Its conclusion mentions that the learning coefficient decreases with depth, but states no rate in the widths.
