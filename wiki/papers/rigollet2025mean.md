---
type: paper
title: "The Mean-Field Dynamics of Transformers"
authors:
  - Philippe Rigollet
year: 2025
venue: "to appear in Proceedings of the ICM 2026, Philadelphia, USA"
arxiv: "2512.01868"
summary: "Surveys the mean-field and interacting-particle picture of transformer attention, including clustering, metastability, the equiangular model and the effect of normalization schemes."
review: draft
---

## What it shows

- Surveys the self-attention dynamics on the sphere, its gradient-flow structure, the several clustering theorems and the connection with Kuramoto synchronization (Sections 3–4).
- Recalls the exponentially long-lived metastable multi-cluster states of the self-attention model: tokens collapse within clusters by a time of order $\beta$, clusters persist up to a logarithm of time of order $\beta$, and then merge through saddle-to-saddle transitions with a staircase energy profile (Section 5, citing Geshkovski et al.).
- Presents the equiangular reduction and its exact clustering rates, contrasts the normalized and unnormalized flows, and writes all normalization schemes through a speed-regulation factor: under the equiangular model $1-\rho(t)\sim \mathrm{e}^{-2t}$ for Post-LN and $1-\rho(t)\sim 1/t^2$ for Pre-LN (Section 6.1–6.2, citing Karagodin et al.).
- Discusses long-context attention, noisy transformers and open questions around these models (Sections 6.3 and 7).

> [!notation]
> - $\beta$ — the inverse temperature of the attention.
> - $\rho(t)$ — the common pairwise inner product of the equiangular token configuration at time $t$.

## Limits

This is a survey and proceedings article: it assembles and attributes results proved in the papers it cites rather than proving new theorems, and its statements about clustering and normalization inherit the simplified toy-model setting (fixed or tied parameters, no feed-forward layers, typically identity query/key/value matrices). The section on noisy transformers states open questions rather than settled answers.
