---
type: paper
title: "Grokking as a Variance-Limited Phase Transition: Spectral Gating and the Epsilon-Stability Threshold"
authors: [Pratyush Acharya, Habish Dhakal]
year: 2026
venue: "arXiv preprint"
arxiv: "2603.15492"
summary: Argues that AdamW grokking on modular arithmetic waits for gradient variance to raise an adaptive stability ceiling, and reports that the generalizing basin is much sharper than the initial threshold set by epsilon.
review: draft
---

## What it shows

- Models AdamW as a variance-gated stochastic process and states a heuristic spectral gating condition for entry into a basin of Hessian sharpness: the sharpness must stay below twice the sum of the root second moment and the denominator constant, divided by the learning rate (Section 3.3, Eq. 5).
- Reports that for a two-hidden-layer ReLU MLP of width 128 trained on modular addition with full-batch AdamW (learning rate 0.0001, weight decay 0.1), the generalizing solution at modulus 41 has Hessian sharpness 721 times the initial stability threshold set by the denominator constant, and that the delay is the time for gradient variance to lift that ceiling (Section 5.4, Figure 7).
- Describes a slingshot as a variance-injection event that raises the second moment in the denominator, lowers the effective step size and lifts the stability ceiling so the run can enter the sharper generalizing basin (Section 6.2).
- Reports that increasing the denominator constant halts slingshots because variance never dominates the denominator, that a very small denominator constant causes the weight norm to diverge, and that an intermediate band near the gradient noise level is needed for grokking (Sections 3.2 and 5.3).

## Limits

- The spectral gating inequality is derived from an adiabatic stochastic differential equation and an edge-of-stability heuristic, not proved for AdamW or networks.
- The experiments use weight decay $0.1$, unlike the unregularized setting of the slingshot observations, and the paper does not report the loss function explicitly.
- The measurement of sharpness is for one MLP on modular addition and does not measure the last-layer weight norm cycles of the slingshot mechanism directly.
