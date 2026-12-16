---
type: result
summary: Under regularity assumptions, the solution of a semilinear parabolic PDE along the paths of an associated diffusion solves a backward stochastic differential equation, the martingale being the gradient times the diffusion coefficient.
rigor: proved
kind: theorem
provenance: published
source: "[[han2018solving]]"
locator: "Equations (16)-(18), Materials and Methods"
assumes: ["[[Suitable regularity assumptions on the coefficients of a semilinear parabolic PDE and its backward stochastic differential representation]]"]
about: ["[[Approximation of solutions of partial differential equations]]"]
review: draft
---

Let $u$ be the solution of a semilinear parabolic partial differential equation in $d$ dimensions with terminal condition $u(T, x) = \psi(x)$, written as in [[Approximation of solutions of partial differential equations]]:

$$\frac{\partial u}{\partial t}(t,x) + \frac{1}{2}\operatorname{tr}\Big(g g^{\top}(t,x)(\nabla_x^2 u)(t,x)\Big) + \nabla u(t,x) \cdot a(t,x) + h\big(t,x,u(t,x),g^{\top}(t,x)\nabla u(t,x)\big) = 0,$$

with terminal condition $u(T,x) = \psi(x)$, where $a$ and $g$ are known coefficient functions and $h$ a known nonlinear function. Let $u_t$ be the [[Ito diffusion|Itô diffusion]]

$$\mathrm{d}u_t = a(t, u_t)\,\mathrm{d}t + g(t, u_t)\,\mathrm{d}Z_t, \qquad u_0 = \xi,$$

driven by a $d$-dimensional [[Standard Brownian motion]] $Z$, and let $(Y_t, \zeta_t)$ be the solution of the [[Backward stochastic differential equation]]

$$\mathrm{d}Y_t = -h\big(t, u_t, Y_t, \zeta_t\big) \, \mathrm{d}t + \zeta_t \, \mathrm{d}Z_t, \qquad Y_T = \psi(u_T).$$

Under suitable regularity assumptions on the coefficient functions $a$, $g$ and $h$, which guarantee that the backward stochastic differential equation has a unique solution, the solution of the partial differential equation and the two backward processes are related by

$$Y_t = u(t, u_t) \qquad \text{and} \qquad \zeta_t = g^{\top}(t, u_t)\, \nabla u(t, u_t)$$

for all $t \in [0, T]$, almost surely. In particular the value of the partial differential equation at the initial point, $u(0, u_0)$, is the initial value $Y_0$ of the backward process, and can be computed by solving the backward stochastic differential equation.

> [!notation]
> - $u_t$ — the state of the forward diffusion along whose paths the equation is read, the [[Ito diffusion|Itô diffusion]] of the wiki; the source writes `X_t`.
> - $a$ — the drift coefficient of the diffusion that the partial differential equation is associated with, a known vector-valued function of time and space; the source writes `mu`.
> - $g$ — the diffusion coefficient of that diffusion, a known matrix-valued function of time and space, the wiki's diffusion coefficient; the source writes `sigma`.
> - $h$ — the nonlinear driver of the equation, a known function of time, space, the solution and its gradient; the source writes `f`.
> - $\psi$ — the terminal condition of the partial differential equation, a known function of space; the source writes `g`.
> - $Z_t$ — the $d$-dimensional standard Brownian motion that drives the diffusion.
> - $Y_t$ — the value process of the backward stochastic differential equation.
> - $\zeta_t$ — the martingale process of the backward stochastic differential equation, an $\mathbb{R}^d$-valued adapted process; the source writes `Z_t`.
> - $\xi$ — the initial state of the diffusion, an $\mathbb{R}^d$-valued random variable.
> - $s$ — a time variable inside an integral of the backward equation.

```quote
Under suitable regularity assumptions on the coefficient functions $\mu$, $\sigma$, and $f$, one can prove existence and up-to-indistinguishability uniqueness of solutions (cf., e.g., [8, 26]). Furthermore, we have that the nonlinear parabolic partial differential equation (1)
is related to the BSDE (16)–(17)
in the sense that
for all $t\in[0,T]$
it holds $\mathbbm{P}$-a.s. that

$$Y_{t}=u(t,X_{t})\qquad\text{and}\qquad Z_{t}=\sigma^{\operatorname{T}}(t,X_{t})\,\nabla u(t,X_{t}),$$
```

## Proof

The source does not prove the relation: it states it and cites Pardoux & Peng 1992 [8] and its reference [26] for the existence and uniqueness of the backward solution under the regularity assumptions, and cites [8, 9] for the relation itself (Materials and Methods, "BSDE Reformulation"). The relation is the nonlinear Feynman–Kac representation: [[Ito's formula]] applied to $u(t, u_t)$ and the martingale representation theorem are the standard route, and the source's Eq. (3) is the backward equation rewritten forwardly by substituting the two identities into the backward equation.

## Remarks

- The source writes the drift `mu`, the diffusion coefficient `sigma`, the driver `f`, the terminal condition `g`, the forward process `X_t` and the martingale process `Z_t`; here the drift is $a$, the diffusion coefficient is $g$, the driver is $h$, the terminal condition is $\psi$, the forward process is $u_t$ and the martingale process is $\zeta_t$, each because the source's letter has one meaning elsewhere in the wiki.
- The regularity assumptions are not spelled out in the source: it says "suitable regularity assumptions" and points to its references. The statement above therefore keeps that wording, and the assumption note of the page names no condition the source does not state.
- The result is an identity between the solution of the partial differential equation and the backward processes along the paths of the diffusion; it says nothing about how the backward stochastic differential equation is solved numerically, which is what [[The deep BSDE method reaches sub-percent relative errors on three partial differential equations in one hundred dimensions]] reports.
- The class of equations is semilinear parabolic partial differential equations, the ones the source's Eq. (1) covers; fully nonlinear equations are outside the word "semilinear". The source reports that its method is "so far not able to deal with the quantum many-body problem due to the difficulty in dealing with the Pauli exclusion principle"; it states nothing about non-smooth terminal conditions.