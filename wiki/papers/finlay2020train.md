---
type: paper
title: "How to Train Your Neural ODE: the World of Jacobian and Kinetic Regularization"
authors: [Chris Finlay, Jörn-Henrik Jacobsen, Levon Nurbekyan, Adam M Oberman]
year: 2020
venue: "International Conference on Machine Learning, PMLR 119"
arxiv: "2002.02798"
summary: Adds a kinetic-energy penalty and a Jacobian penalty to the maximum-likelihood objective of a continuous normalizing flow, making the learned dynamics easy for the adaptive solver to integrate and cutting training time by many hours.
review: draft
---

> [!notation]
> - $v$ — the velocity field of the flow: this wiki writes the vector field $f$ of [[ODE network]] as $v$, as [[The log-density of a continuous-time flow changes at the trace of the Jacobian]] does; the source writes it `f`.
> - $T$ — the final time of the flow, as the source writes it; held fixed as the depth grows, as in [[ODE network]].
> - $\kappa_{\mathrm{K}}$ — the strength of the kinetic-energy regularization; the source writes it `lambda_K`.
> - $\kappa_{\mathrm{J}}$ — the strength of the Jacobian regularization; the source writes it `lambda_J`.
> - $\zeta_\tau$ — the state of the flow at time $\tau$; the source writes it `z`, with `t` the time.
> - $\tau$ — the running time inside the integrals of the penalties; the source writes it `s`.
> - $J$ — the Jacobian $\partial v / \partial \zeta$ of the velocity field with respect to the state; the source writes it `grad f`.
> - $\mathrm{F}$ — the subscript that marks the Frobenius norm of a matrix.

## What it shows

- Observes that the maximum-likelihood objective of a continuous normalizing flow (FFJORD) has many maximizers: the log-likelihood of the learned flow depends only on the endpoint density, so a flow that maps the data to the base distribution with erratic, fluctuating trajectories scores as well as one that travels in straight lines at constant speed, and the erratic dynamics make the adaptive solver take many small steps (Sections 1 and 2.2, Figure 1).
- Proposes the RNODE objective: the negative log-likelihood of the flow plus a kinetic-energy penalty $\kappa_{\mathrm{K}} \int_{0}^{T\,} \lVert v(\zeta(x_i,\tau),\tau) \rVert^2 \mathrm{d}\tau$, whose minimizer over flows carrying the data to the base is the Benamou–Brenier optimal-transport path — straight lines at constant speed — plus a Jacobian penalty $\kappa_{\mathrm{J}} \int_{0}^{T\,} \lVert J(\zeta(x_i,\tau),\tau) \rVert_{\mathrm{F}}^2 \mathrm{d}\tau$ that controls the regularity of the map off the training trajectories (Sections 3 and 4, Eq. (17)).
- Gives both penalties as augmentations of the ODE solved in the forward pass — the kinetic energy and the integrated squared Frobenius norm are state variables of the augmented system — and estimates the divergence and the Frobenius norm by the same Monte-Carlo trace estimate, so the implementation scales linearly in the number of solver steps as FFJORD does (Section 5, RNODE).
- Reports empirically that the regularized flow reaches the same log-likelihood as unregularized FFJORD at a fraction of the wall-clock training time — 24.4 hours against 68.5 on MNIST and 31.8 against 91.3 on CIFAR10, at 0.97 and 3.38 bits/dim, the two datasets on which the source trains both models, with the regularized flow alone on downsampled ImageNet64 and CelebA-HQ256 — and that the number of function evaluations of the adaptive solver correlates strongly with the Frobenius norm of the Jacobian during training (Section 4, Figure 3; Table 1).
- Reports that with the regularization a fixed-grid four-stage Runge-Kutta solver with step size $0.25$ suffices during training on MNIST and CIFAR10, where the reference FFJORD implementation needs an adaptive Runge-Kutta 4(5) solver at tolerance $10^{-5}$ and less accurate solvers give numerically unstable training (Section 6).

## Limits

- The gain is empirical and measured on generative modeling with continuous normalizing flows; the paper states no theorem that the regularized flow solves a problem as well or that the regularization bounds the solver's work.
- The kinetic-energy penalty constrains the trajectories only on the training data; the Jacobian penalty is the paper's answer for off-distribution regularity, by analogy with gradient regularization (Section 4).
- The paper's own claim of a "theoretically-grounded" regularization is the Benamou–Brenier correspondence, which holds for the population objective, not for the fitted model.
- The comparison of training times is against the authors' own run of vanilla FFJORD on the same hardware; the numbers of the original FFJORD paper differ (Table 1).