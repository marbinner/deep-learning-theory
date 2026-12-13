---
type: paper
title: "Neural Controlled Differential Equations for Irregular Time Series"
authors: [Patrick Kidger, James Morrill, James Foster, Terry Lyons]
year: 2020
venue: "Advances in Neural Information Processing Systems 33"
arxiv: "2005.08926"
summary: Replaces the time-driven ODE of a neural ODE by a controlled differential equation driven by the interpolated data path, a continuous-time model of irregularly sampled and partially observed time series.
review: draft
---

> [!notation]
> - $q_t$ — the data path: the natural cubic spline through the observations $(x_i, \tau_i)$, valued in $\mathbb{R}^{v+1}$ with the time as its last channel; the source writes it `X_t`.
> - $u_t$ — the state of the controlled differential equation at time $t$; the source writes it `z_t`.
> - $g_\theta$ — the vector field of the model: a neural network from the hidden state to $m \times (v+1)$ matrices, with $m$ the width; the source writes it `f_theta`.
> - $\zeta_\theta$ — the neural network that maps the first observation to the initial hidden state, as the source writes it.
> - $v$ — the number of channels of each observation, as the source writes it.
> - $\tau_n$ — the time of the last observation; the source writes it `t_n`.
> - $s$ — the running time inside the integrals of the equation; the source writes it `s`.
> - $r_{\theta,q}$ — the ordinary differential field that the driven equation reduces to when the data path is differentiable, $r_{\theta,q}(u,s) = g_\theta(u)\,\frac{\mathrm{d}q}{\mathrm{d}s}(s)$; the source writes it `g_{theta,X}`.
> - $a_\theta$ — the vector field of the alternative model that reads the data path directly, in the containment theorem; the source writes it `h_theta`.
> - $\mathcal{T}$ — the time horizon of the solve, $\tau_n - \tau_0$; the source writes it `L = t_n - t_0`.
> - $N$ — the memory footprint of the vector field in the adjoint backpropagation; the source writes it `H`.
> - $\omega$ — the width of the final hidden layer of the vector field, in the parameter count; the source writes it `omega`.

## What it shows

- Defines the neural controlled differential equation as the solution of the controlled differential equation driven by the interpolated data path, $u_t = u_{\tau_0} + \int_{\tau_0}^{t} g_\theta(u_s)\,\mathrm{d}q_s$ with $u_{\tau_0} = \zeta_\theta(x_0, \tau_0)$, where $q$ is the natural cubic spline with knots at the observations and values $(x_i, \tau_i)$: the observations enter through the driver of the equation, so the model reads data that arrives at arbitrary times, and the initial condition avoids translational invariance (Section 3, Eq. (3)).
- Shows that when $q$ is differentiable the equation reduces to an ordinary differential equation with the field $r_{\theta,q}(u,s) = g_\theta(u)\,\frac{\mathrm{d}q}{\mathrm{d}s}(s)$, so the model is evaluated by the same solvers and trained by the same adjoint method as a neural ODE, across observations and at a memory footprint of $O(L + N)$ (Sections 3.2 and 3.4), with $L$ the time horizon and $N$ the memory footprint of the vector field.
- Proves (Theorem B.14, stated informally in Section 3.1) that the action of a linear map on the terminal value of a neural controlled differential equation is a universal approximator from sequences in $\mathbb{R}^v$ to $\mathbb{R}$ (Appendix B).
- Proves (Theorem C.1, stated informally in Section 3.3) that every equation of the form $u_t = u_{\tau_0} + \int_{\tau_0}^{t} a_\theta(u_s, q_s)\,\mathrm{d}s$ may be represented exactly by a neural controlled differential equation of the form $u_t = u_{\tau_0} + \int_{\tau_0}^{t} g_\theta(u_s)\,\mathrm{d}q_s$, and not conversely: the data-driven model class strictly contains the alternative in which the vector field reads the data directly (Appendix C). See [[A neural controlled differential equation represents every model whose vector field reads the data directly, and more]].
- Reports on CharacterTrajectories with 30%, 50% and 70% of the observations dropped that the neural controlled differential equation reaches 98.7%, 98.8% and 98.6% test accuracy, against 95.4%, 96.0% and 95.3% for the ODE-RNN, at about an order of magnitude less memory, and that its accuracy stays roughly constant as the dropped fraction grows while the other models decrease (Section 4.1, Table 1).
- Reports on PhysioNet sepsis prediction, irregularly sampled and partially observed with 10.3% of values observed, that with observational intensity the neural controlled differential equation reaches the best test AUC, 0.880, and that without it every model performs substantially worse and the neural controlled differential equation loses the most (Section 4.2, Table 2).
- Reports on Speech Commands, regularly spaced and fully observed, that the neural controlled differential equation reaches 89.8% test accuracy against 65.9% for the ODE-RNN, with very little memory — 0.167 GB against 1.40 GB for the ODE-RNN — and that the other baselines show large variance from runs that fail to train while the neural controlled differential equation trains consistently (Section 4.3, Table 3).

## Limits

- The universal approximation and the strict-containment results are stated about continuous vector fields and continuous paths in the appendices; the informal statements in the text quantify over the model classes of feedforward networks and natural cubic spline interpolation, and the containment theorem needs the hidden width $m$ strictly larger than $v + 1$ (Theorem C.1).
- The adjoint method "should be used with care, as some systems are not stable to evaluate in both the forward and backward directions" (Section 3.4); finite-time blow-up is excluded only under a global Lipschitz condition on the vector field.
- The neural controlled differential equation is roughly five times slower than recurrent models in the source's implementation, through a Python solver with variable step size (Section 6.3, "Speed of computation").
- The spline interpolation of the data path is not causal: $q_t$ depends on observations with $\tau_i > t$, which rules out real-time use (Section 6.4, "Choice of the data path").
- The final affine layer of a feedforward vector field costs $O(m v \omega)$ scalars, with $\omega$ the size of the last layer's weight block, which forced small hidden widths in the experiments to keep the parameter counts comparable across models (Section 6.3, "Number of parameters").
- The experiments are classification only, on three datasets, with hyperparameters selected to optimize the ODE-RNN baseline (Section 4; Appendix D.1).