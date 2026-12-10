---
type: definition
kind: object
title: "Standard Brownian motion"
aliases: [Brownian motion, Wiener process]
summary: A stochastic process that starts at zero and has independent increments over disjoint time intervals, each increment being Gaussian with variance equal to the length of the interval.
source: "[[berglund2021longtime]]"
locator: "Section 1.1.1"
review: draft
---

A **standard Brownian motion**, also called a standard Wiener process, is a stochastic process $(Z_t)_{t \ge 0}$ such that $Z_0 = 0$; for all $t' > t \ge 0$, the increment $Z_{t'} - Z_t$ is independent of the values of the process up to time $t$; and that increment is Gaussian, $Z_{t'} - Z_t \sim \mathcal{N}(0, t' - t)$.

```quote
Standard Brownian motion (also called the standard Wiener process)
is the stochastic process $\{W_{t}\}_{t\mathbin{\geqslant}0}$ satisfying:

- 1.

$W_{0}=0$;

- 2.

Independent increments: for all $t>s\mathbin{\geqslant}0$, $W_{t}-W_{s}$ est
independent of $\{W_{u}\}_{u\mathbin{\leqslant}s}$;

- 3.

Stationary increments: for all $t>s\mathbin{\geqslant}0$, $W_{t}-W_{s}$ follows a normal
law ${\mathscr{N}}(0,t-s)$.
```

> [!notation]
> - $Z_t$ — the standard Brownian motion in one dimension, indexed by time $t$; the source writes `W_t`.

## Remarks

- The source writes the process `W_t`; here it is $Z_t$, the letter the wiki uses for the Wiener process that drives a diffusion ([[Forward diffusion process]]).
- The definition fixes the finite-dimensional distributions: the process is Gaussian with mean zero and covariance $\mathbb{E}[Z_t Z_{t'}] = \min(t, t')$. The source records this as a property and notes that a centred Gaussian process with that covariance is a standard Brownian motion (Section 1.1.2).
- Continuity of the paths is not part of the definition but a theorem about it: the source proves that a process satisfying the definition exists whose trajectories are continuous, and that its paths are almost surely nowhere differentiable (Section 1.1.1 and Theorem in Section 1.1.2).
- An $m$-dimensional Brownian motion has independent one-dimensional Brownian motions as components; the source states this in a remark after the definition (Section 1.1.1).
