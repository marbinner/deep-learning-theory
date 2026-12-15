---
type: paper
title: "High-Dimensional Analysis of Gradient Flow for Extensive-Width Quadratic Neural Networks"
authors: [Simon Martin, Giulio Biroli, Francis Bach]
year: 2026
venue: arXiv preprint
arxiv: "2601.10483"
summary: The high-dimensional dynamics of gradient flow and Langevin dynamics for a quadratic-activation student on a quadratic-activation teacher; at the Bayes-optimal temperature the Langevin stationary measure is that posterior.
review: draft
---

## What it shows

> [!notation]
> - $\alpha$ — the ratio of samples to the square of the input dimension, $n/d^2$.
> - $\kappa$ — the width ratio of the student: its number of hidden units over the input dimension, $m/d$; $\kappa^\star$ the same for the teacher, $m^\star/d$.
> - $\Delta$ — the variance of the Gaussian label noise on the teacher's outputs.
> - $\beta$ — the inverse temperature of the Langevin dynamics: the strength of its noise, at zero noise the gradient flow.
> - $\xi$ — the variance of the effective Gaussian noise that the finite sample count and the label noise act as on the teacher matrix in the long-time dynamics.
> - $r$ — the integrated response of the dynamics: how much of the past the long-time drift remembers.

- In the limit where the input dimension, both widths and the sample count grow together, with the widths like the dimension and the sample count like its square, derives a set of dynamical equations distributionally equivalent to gradient flow and Langevin dynamics on the empirical loss of a two-layer network with centered quadratic activation, in the spirit of dynamical mean-field theory.
- Under an $\ell_2$ regularization and a steady-state assumption on the dynamics, reduces gradient flow at long times to a denoising flow (the Oja flow) with effective noise variance $\xi$, and obtains a closed scalar system (Claim 3) whose solution describes the long-time limit of the estimator for almost all initializations, under Assumption 3, which the source calls a conjectured structural property of the long-time dynamics and leaves unproved; the derivation is a physics calculation supported by numerical simulations, not a proof.
- Under a time-translational-invariance and fluctuation–dissipation assumption, obtains the stationary measure of the Langevin dynamics at any inverse temperature $\beta$, and shows that at $\beta = \alpha/\Delta$ with the $\ell_2$ penalty matched to the prior, it coincides with the Bayes-optimal posterior of the same quadratic-activation model of [[maillard2024bayes]]: Langevin dynamics at that temperature samples the posterior.
- Shows that in the zero-temperature limit the stationary measure concentrates on the global minimizers of the regularized empirical loss and matches the long-time equations of gradient flow, which the paper reads as evidence that gradient flow converges to a global minimum.
- Characterizes the interpolation threshold as a function of the widths, and, in the small regularization limit, derives an explicit expression of the perfect recovery threshold; for the unregularized dynamics conjectures the perfect recovery threshold and supports it numerically.

## Limits

- The dynamical equations, the steady-state and time-translational-invariance assumptions, and the Gaussian equivalence between the rank-one sensing matrices of the quadratic model and Gaussian orthogonal ensemble matrices are not proved; the paper states that a rigorous treatment is left for further work (Section 5).
- The analysis is of the regularized empirical loss with $\ell_2$ regularization and of a quadratic cost with Gaussian label noise; the unregularized case is treated by conjectures supported numerically (Section 3.4).
- The Langevin sampling result is for the equilibrium of the stochastic dynamics at a stated inverse temperature, not for gradient descent or gradient flow, which are its zero-noise limits.