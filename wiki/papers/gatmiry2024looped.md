---
type: paper
title: "Can Looped Transformers Learn to Implement Multi-step Gradient Descent for In-context Learning?"
authors: ["Khashayar Gatmiry", "Nikunj Saunshi", "Sashank J. Reddi", "Stefanie Jegelka", "Sanjiv Kumar"]
year: 2024
arxiv: "2410.08292"
summary: Proves that the global minimizer of a linear looped transformer on in-context linear regression implements multi-step preconditioned gradient descent, and reports loss improvements from extra test loops.
review: draft
---

## What it shows

- Studies a linear looped transformer with weight sharing on in-context linear regression with Gaussian prompts and squared population loss (Sections 3.1 to 3.5).
- Proves that the global minimizer of the population loss implements $L$ steps of preconditioned gradient descent whose preconditioner approximates the inverse population covariance, and that gradient flow converges to it under a gradient-dominance condition (Theorems 3.2 and 3.3, Section 3.7).
- Reports empirically that looped models trained with only 2 or 5 loops keep decreasing their loss when evaluated with arbitrarily many loops, on both in-distribution and out-of-distribution covariance prompts (Section 5.3, Figure 3).
- Reports that a one-layer model looped $L$ times roughly matches an $L$-layer unlooped model (Section 5.1).

## Limits

The theory is for a linear self-attention looped transformer with Gaussian inputs and squared loss, not for nonlinear softmax transformers or general tasks. The empirical out-of-distribution check changes the input covariance only; the experiments use $d=10$ and the training details follow the codebase of Ahn et al. (2023), so the optimizer and stopping rule are not reported in this paper (Section 5).
