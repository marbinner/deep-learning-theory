---
type: paper
title: "A Random Change of Variables and Applications to the Stochastic Porous Medium Equation with Multiplicative Time Noise"
authors: ["Sergey V. Lototsky"]
year: 2007
venue: "Communications on Stochastic Analysis 1(3)"
arxiv: "0707.3155"
doi: "10.31390/cosa.1.3.01"
summary: "Shows that a linear term, with or without noise, can be removed from an evolution equation whose right side is homogeneous by rescaling the solution and changing the clock, and applies this to the stochastic porous medium equation."
review: draft
---

## What it shows

- **Proposition 2.3**: let the right side $F$ of an evolution equation $\dot v=F(v)$, which may contain derivatives in space, be homogeneous of degree $\gamma\ge1$ under positive rescaling. Then the classical solutions of the equation with an added linear term, $\dot u=F(u)+g(t)\,u$, are exactly $u(t)=h(t)\,v(\tau(t))$, with $h(t)=\exp\bigl(\int_0^t g(s)\,\mathrm{d}s\bigr)$ and $\tau(t)=\int_0^t h(s)^{\gamma-1}\,\mathrm{d}s$.
- The proposition also allows white noise in the coefficient of the linear term. The factor $h$ then has a random part, and the clock $\tau$ is random.
- For the porous medium equation the same formula holds for solutions in the weak sense (Proposition 3.2). Remark 3.4 credits the case of a constant $g$ without noise to Gurtin and MacCamy, and notes that the formula also covers solutions that change sign.
- The text after Remark 3.4 takes a constant $g=-\alpha<0$. The clock then stays below a finite bound, and for large $\alpha$ a solution that would blow up at a finite time exists for all times.
- With the formula, existence, uniqueness and the long-time behaviour of the stochastic porous medium equation follow from what is known without noise (Theorems 3.5, 4.1 and 4.3).

> [!notation]
> - $F$ — the right side of the equation without the linear term, homogeneous of degree $\gamma$.
> - $\gamma$ — the degree of homogeneity.
> - $v$, $u$ — a solution without the linear term, and the one with it that has the same initial value.
> - $g$ — the coefficient of the linear term, a function of time.
> - $\alpha$ — the strength of a constant damping.
> - $h$ — the factor by which the solution is rescaled.
> - $\tau$ — the new clock.
> - $s$ — time, as a variable of integration.

## Limits

- The paper is about evolution equations and does not mention learning. Weight decay is a linear term with a constant negative $g$, which is why the wiki cites it.
- The unknown is one function of time and space. The gradient flow of several parameters is a system, which the proposition does not name.
- The text after Remark 3.4 prints the bound of the clock as $1/\alpha$. By the definition in Proposition 2.3 it is $1/((\gamma-1)\alpha)$.
- The formula gives a solution in closed form only where the equation without the linear term has one.
