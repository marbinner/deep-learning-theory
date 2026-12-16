---
type: definition
kind: object
title: "Backward stochastic differential equation"
aliases: [BSDE]
summary: "A stochastic equation read backwards from a terminal condition at a fixed final time: the value process at each time is the terminal condition plus an integral of its driver, minus a stochastic integral against a Brownian motion."
source: "[[han2018solving]]"
locator: "Equations (16)-(17), Materials and Methods"
review: draft
---

Fix a horizon $T > 0$ and a $d$-dimensional [[Standard Brownian motion]] $Z$ on a probability space $(\Omega, \mathcal{F}, \mathbb{P})$ with its normal filtration, and an [[Ito diffusion|Itô diffusion]] $u$ with drift $a$ and diffusion coefficient $g$ and initial state $\xi$:

$$\mathrm{d}u_t = a(u_t)\,\mathrm{d}t + g(u_t)\,\mathrm{d}Z_t, \qquad u_0 = \xi .$$

A **backward stochastic differential equation** (BSDE) is a stochastic equation for an adapted triple of processes $(u, Y, \zeta)$, with values in $\mathbb{R}^d \times \mathbb{R} \times \mathbb{R}^d$, in which the value process $Y$ is given at the terminal time $T$ and read backwards from there, along the paths of the diffusion $u$:

$$\mathrm{d}Y_t = -h\big(t, u_t, Y_t, \zeta_t\big) \, \mathrm{d}t + \zeta_t \, \mathrm{d}Z_t, \qquad Y_T = \psi(u_T),$$

for all $t \in [0, T]$, where $\xi$ is an $\mathbb{R}^d$-valued initial condition, $\psi : \mathbb{R}^d \to \mathbb{R}$ the **terminal condition**, and $h : [0, T] \times \mathbb{R}^d \times \mathbb{R} \times \mathbb{R}^d \to \mathbb{R}$ the **driver**. The diffusion runs forward from the initial condition, and the equation determines $Y$ and $\zeta$ backwards from the terminal condition. Under suitable regularity assumptions on the coefficient functions $a$, $g$ and $h$, the source states that a solution exists and is unique up to indistinguishability.

> [!notation]
> - $T$ — the terminal time of the backward stochastic differential equation, the fixed final time at which the terminal condition is given.
> - $u$ — the state process along whose paths the backward equation is read, an [[Ito diffusion|Itô diffusion]] with drift $a$ and diffusion coefficient $g$, the forward process of the wiki; the source writes `X_t`.
> - $Y_t$ — the value process of the backward stochastic differential equation, a real-valued adapted process.
> - $\zeta_t$ — the martingale process of the backward stochastic differential equation, an $\mathbb{R}^d$-valued adapted process; the source writes `Z_t`.
> - $Z$ — the $d$-dimensional standard Brownian motion that drives the diffusion, the wiki's Brownian motion.
> - $\xi$ — the initial condition of the forward process $u$, an $\mathbb{R}^d$-valued random variable.
> - $a$ — the drift coefficient of the forward diffusion, the wiki's drift; the source writes `mu`.
> - $g$ — the diffusion coefficient of the forward diffusion, the wiki's diffusion coefficient.
> - $\psi$ — the terminal condition of the backward stochastic differential equation, a function from $\mathbb{R}^d$ to $\mathbb{R}$; the source writes `g`.
> - $h$ — the driver of the backward stochastic differential equation, a function of time, the state, the value and the martingale process; the source writes `f`.
> - $s$ — a time variable inside an integral of the backward equation.

```quote
Consider the following BSDE [...] for which we are seeking for a $\{\mathcal{F}_{t}\}_{t\in[0,T]}$-adapted solution process $\{(X_{t},Y_{t},Z_{t})\}_{t\in[0,T]}$ with values in ${\mathbb{R}}^{d}\times{\mathbb{R}}\times{\mathbb{R}}^{d}$. Under suitable regularity assumptions on the coefficient functions $\mu$, $\sigma$, and $f$, one can prove existence and up-to-indistinguishability uniqueness of solutions (cf., e.g., [8, 26]).
```

## Remarks

- The source writes the forward equation with the symbol `X_t` for the process, `\xi` for its initial value, `mu` for the drift, `sigma` for the diffusion coefficient and `dW_s` for the Brownian motion; here the forward process is the [[Ito diffusion|Itô diffusion]] $u$ of the wiki, the drift is $a$ and the diffusion coefficient is $g$, because $X$, $f$ and $W$ have one meaning each in the wiki. The initial condition is $\xi$, declared above.
- The source writes the driver as `f(s,X_s,Y_s,Z_s)`, the terminal condition as `g` and the martingale process as `Z_t`; here the driver is $h$, the terminal condition is $\psi$ and the martingale process is $\zeta$, because $f$, $g$ and $Z$ have one meaning each in the wiki. The source's Eq. (17) is the integral form of the equation above — the value process as an integral of the driver from $t$ to the terminal time, minus the stochastic integral of the martingale process against the Brownian motion — and the differential form above is the same equation.- The equation is read backwards from the terminal condition: $Y_T = \psi(u_T)$ is given, and the pair $(Y, \zeta)$ is what the equation determines. This is what makes the equation a tool for a partial differential equation with a terminal condition, as [[A semilinear parabolic PDE has a backward stochastic differential representation]] states.
- Existence and uniqueness are not proved here: the source cites Pardoux & Peng 1992 and its reference [26] for them under regularity assumptions on $a$, $g$ and $h$ (Materials and Methods).