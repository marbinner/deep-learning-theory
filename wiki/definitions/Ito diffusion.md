---
type: definition
kind: object
title: "Itô diffusion"
aliases: [Ito stochastic differential equation, Ito diffusion, SDE, stochastic differential equation]
summary: A stochastic process in Euclidean space whose infinitesimal change is a drift in time plus a diffusion coefficient times the increment of a Brownian motion, with a unique solution for all times.
source: "[[berglund2021longtime]]"
locator: "Section 1.3, Definition"
review: draft
---

An **Itô diffusion** is a stochastic process $(u_t)_{t \ge 0}$ in $\mathbb{R}^n$ that satisfies

$$\mathrm{d}u_t = a(u_t)\,\mathrm{d}t + g(u_t)\,\mathrm{d}Z_t, \qquad t \ge 0,$$

where $Z_t$ is an $m$-dimensional [[Standard Brownian motion]], the **drift** $a : \mathbb{R}^n \to \mathbb{R}^n$ and the **diffusion coefficient** $g : \mathbb{R}^n \to \mathbb{R}^{n \times m}$ are such that the equation has a unique solution for all times.

```quote
A time-homogeneous Ito diffusion is a stochastic process [...] satisfying an SDE of the form [...] where $W_{t}$ is a standard Brownian motion of dimension $m$, and the
drift coefficient $f:\mathbb{R}^{n}\to\mathbb{R}^{n}$ and diffusion
coefficient $g:\mathbb{R}^{n}\to\mathbb{R}^{n\times m}$ are such that the SDE (1.3.2)
admits a unique solution for all times.
```

> [!notation]
> - $u_t$ — the state of the process at time $t$; the source writes `X_t`.
> - $a$ — the drift coefficient of the diffusion, a map from the state to $\mathbb{R}^n$; the source writes `f`.
> - $g$ — the diffusion coefficient of the diffusion, a map from the state to $\mathbb{R}^{n \times m}$.

## Remarks

- The source calls the process a *time-homogeneous* Itô diffusion, because $a$ and $g$ do not depend on time. The time-inhomogeneous version, in which they also depend on $t$, is used in the source's Section 1.2 and is the equation of the same name; the results on this page are stated for the time-homogeneous case.
- The source writes the state `X_t`, the drift `f` and the Brownian motion `W_t`; here the state is $u_t$, because $X$ is the matrix of training inputs throughout the wiki, and the drift is $a$, because $f$ is the model's function. The diffusion coefficient is $g$ in both.
- The differential notation is informal on its own: the source reads the equation as an integral equation, and a strong solution is an adapted process that satisfies it almost surely, with both integrals finite almost surely (Section 1.2.3).
- The source proves existence and uniqueness of a strong solution under a global Lipschitz condition and a bounded-growth condition on the drift and the diffusion coefficient (Section 1.2.3). The definition assumes the unique solution rather than these conditions, so a statement about solutions names the conditions separately.
