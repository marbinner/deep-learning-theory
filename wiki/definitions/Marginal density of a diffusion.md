---
type: definition
kind: quantity
title: "Marginal density of a diffusion"
summary: The probability density of the state of a diffusion at a given time, obtained from the transition density and the density of the initial state.
source: "[[berglund2021longtime]]"
locator: "Section 1.3.4, Eq. (1.3.76)"
uses: ["[[Ito diffusion]]"]
review: draft
---

Let $(u_t)_{t \ge 0}$ be a diffusion with transition density $q_t$, so that $q_t(u, u')$ is the density of $u_t$ at $u'$ given that $u_0 = u$, and let the distribution of $u_0$ have density $\rho_0$. The **marginal density of the diffusion** at time $t$ is the density $\rho(t, \cdot)$ of $u_t$, given by

$$\rho(t, u') = \int q_t(u, u')\,\rho_0(u)\,\mathrm{d}u .$$

```quote
Assume the distribution of $X_{0}$ admits a density $\rho$ with respect to
Lebesgue measure. Then $X_{t}$ has the density [...]
```

> [!notation]
> - $\rho(t, u')$ — the marginal density of the diffusion at time $t$, evaluated at the state $u'$; the source writes `\rho(t,y)`.
> - $q_t$ — the transition density of the diffusion: the density of the state at time $t$ given the state at time zero.

## Remarks

- The source writes the state at which the density is evaluated as `y` and the initial state as `x`; here the state is $u$ and the evaluation point is $u'$, because $x$ is an input of the model and $y$ a label throughout the wiki.
- The definition assumes that the transition density exists. The source states the Fokker–Planck equation under the same assumption, and says that the equation holds when the density is smooth (Section 1.3.4).
- The marginal density is a quantity of the diffusion and not a condition on a learning setup: a result that determines it names it in `quantity` and does not hold under it.
