---
type: paper
title: "The Step Decay Schedule: A Near Optimal, Geometrically Decaying Learning Rate Procedure For Least Squares"
authors: [Rong Ge, Sham M. Kakade, Rahul Kidambi, Praneeth Netrapalli]
year: 2019
venue: "Conference on Neural Information Processing Systems (NeurIPS) 2019"
arxiv: "1904.12838"
summary: The step-decay schedule brings SGD's final iterate on least squares near the minimax rate, unlike any polynomially decaying step size; its continuous counterpart, the exponential decay, beats the polynomial schemes on a residual net.
review: draft
---

> [!notation]
> - $T$ — the number of iterations SGD is run for, which the schedule needs in advance; the source writes it `T`.
> - $\gamma$ — the decay rate of the continuous schedule of Equation 7; the source writes it `b`, which this wiki gives to the bias vector.

## What it shows

- Step-decay schedules cut the learning rate by a constant factor every constant number of epochs, so the rate decays geometrically; for the final iterate of SGD on streaming least squares they come within log factors of the minimax rate, while any polynomially decaying step-size scheme is sub-optimal by a condition-number factor in the strongly convex case and by a factor of $\sqrt{T}$ in the non-strongly convex one (Abstract, Sections 3.1 and 3.2).
- The continuous counterpart of the step-decay schedule is the exponential decay $\eta_t = \eta_0 \exp(-\gamma t)$ (Equation 7), which the paper contrasts with the two polynomial schemes $\eta_0/(1+\gamma t)$ and $\eta_0/(1+\gamma\sqrt{t})$ (Equations 5 and 6).
- On a 44-layer pre-activation residual net trained on CIFAR-10 with Nesterov momentum 0.9, batch size 128, 100 epochs and $\ell_2$ regularisation 0.0005, the exponential scheme beats both polynomial schemes on the training function value and on the test 0/1 error (Section 4, Figure 2, Table 2).

## Limits

The optimality results are for the final iterate of SGD on streaming least squares regression, with and without strong convexity, and the step-decay schedule needs the number of iterations $T$ in advance. The comparison with the exponential schedule is one experiment on one architecture and one dataset, with the decay parameters chosen by grid search, and the paper's own wording is that the exponential scheme is the "continuous counterpart" of step decay rather than a schedule it analyses. The paper reports that the anytime behaviour of the final iterate is poor in a limsup sense for every step-size scheme it considers, step decay included.
