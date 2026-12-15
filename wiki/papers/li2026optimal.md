---
type: paper
title: "Optimal Learning Rate Schedules under Functional Scaling Laws: Power Decay and Warmup–Stable–Decay"
authors: [Binghui Li, Zilin Wang, Fengling Chen, Shiyang Zhao, Ruiheng Zheng, Lei Wu]
year: 2026
venue: "Conference on Learning Theory (COLT) 2026"
arxiv: "2602.06797"
doi:
summary: Solves optimal learning-rate schedule design under the functional scaling law of kernel regression, finding a phase transition between power decay and a warmup-stable-decay-like schedule with delayed decay.
review: draft
---

> [!notation]
> - $s$ — the source exponent of the functional scaling law: how hard the target is to learn.
> - $q$ — the capacity exponent of the functional scaling law: how many degrees of freedom the kernel has.
> - $c$ — the constant of the FSL equivalence relation, $\eqsim$.
> - $N$ — the training horizon: the number of steps, or of samples in the statistical statements.
> - $\eta_{\mathrm{stability}}$ — the stability threshold: the largest learning rate at which training stays stable, written $\eqsim 1$ after rescaling.
> - $r$ — the decay ratio: the fraction of the horizon over which the decay runs.
> - $\kappa$ — the exponent of the optimal decay ratio, $(1 - 1/q - s)/(2 - 1/q)$.
> - $\zeta$ — the shape profile of a fractional schedule, as a function of the relative training progress $z/N$.
> - $z$ — the training step, running over $[0, N]$.
> - $\alpha$ — the effective exponent $\min\{q, p+1\}$ of a fixed decay shape.
> - $\gamma$ — the smoothness exponent of the target's Fourier coefficients in the MLP experiment.

## What it shows

- Under the functional scaling law (FSL) framework of Li et al. (2025), training dynamics decompose into signal learning, governed by a source exponent $s > 0$, and noise forgetting, governed by a capacity exponent $q > 1$, with smaller $s$ a harder task (Section 3); in the notation of the paper these are written `$s$` and `$q$`.
- **Theorem 4.1**: minimising the final-step loss over learning-rate schedules bounded by a stability threshold $\eta_{\mathrm{stability}}$ for a fixed horizon $N$ has a sharp phase transition at $s_c = 1 - 1/q$: in the easy-task regime $s > 1 - 1/q$ the optimum is power decay from the beginning of training; in the hard-task regime $s < 1 - 1/q$ it is stable-then-decay, holding the rate at $\eta_{\mathrm{stability}}$ and decaying with exponent $2q - 1$ in training steps (Theorems A.4 and A.5), and in the hard regime the optimal decay ratio is $r^\star \eqsim N^{-\kappa}$ with $\kappa = (1 - 1/q - s)/(2 - 1/q)$. Task difficulty determines when to decay; capacity determines the decay exponent.
- **Theorems 5.2 and 5.3**: for fractional schedules $\eta_N(z) = \bar{\eta}\,\zeta(z/N)$ with terminal decay $\zeta \eqsim (1-x)^p$, the boundary between the regimes shifts to $s = 1 - 1/\alpha$ with $\alpha = \min\{q, p+1\}$, and any $p > q - 1$ attains the optimal rate without matching the exact optimal exponent $2q - 1$: precise tuning of the decay shape is often unnecessary, while overly slow terminal decay leads to schedule-induced capacity saturation.
- **Theorem 6.3**: for one-pass [[Stochastic gradient descent (definition)|SGD]] in kernel regression under source and capacity conditions, the power-decay schedule $\eta_k = \eta_0(1 - k/N)^p$ with $p > q - 1$ and the stated $\eta_0$ attains the last-iterate rate $N^{-sq/(sq+1)}$ in the easy-task regime, matching the minimax lower bound without logarithmic factors, which the paper calls the first such last-iterate result.
- Experiments support the transition: on nonlinear regression with two-layer ReLU [[Multilayer perceptron|MLP]]s, the harder target ($\gamma = 0.6$) prefers a decay ratio $r = 0.5$ while the easier target ($\gamma = 10$) prefers decay from the start ($r = 1$) (Section 7.1); on CIFAR-100 with ResNet-18, the harder 100-class task prefers $r = 0.4$ while the easier binary task prefers $r = 1$ (Section 7.2).

## Limits

- The exact optimality results are for the FSL model of kernel regression under power-law spectral structure (Assumption 3.2), a fixed horizon $N$ and a constant stability threshold; the transition is proved for that model, and the neural-network experiments test the predicted direction, not the exponents.
- At the boundary $s = 1 - 1/q$ the scaling analysis does not distinguish immediate from delayed decay, because whether the stability constraint is active depends on problem-dependent constants (Section 4).
- The FSL decomposition itself (signal learning and noise forgetting) is the framework the paper builds on, not something it re-derives here.