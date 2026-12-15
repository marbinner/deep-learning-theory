---
type: result
summary: "At every weight norm, equal magnitudes on the three target coordinates and no weight elsewhere maximize a smooth unit's absolute derivative correlation with the label."
kind: theorem
rigor: proved
assumes: ["[[A rotated triple with independent label flips]]"]
independent-of: [initialization, objective, algorithm, regime]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Take [[A rotated triple with independent label flips]]. For a [[Hidden units with a linear odd part|hidden unit]] at zero bias define the size of its activation derivative correlation by

$$\chi(w)=\frac{|\mathbb E[y\varphi'(w^\top x/\sqrt d)]|}{\beta}.$$

Suppose $\varphi''(z)=h(z^2)$ for a continuous, positive, strictly decreasing convex function $h$ on $[0,\infty)$. Write $\psi(z)=\varphi'(z)-\varphi'(0)$. For every $r>0$, with $a=r/\sqrt{3d}$,

$$\max_{\lVert w\rVert=r}\chi(w)=\frac{3\psi(a)-\psi(3a)}4.$$

Precisely the weights with latent coordinates $A^\top w$ of magnitude $r/\sqrt3$ on the three target coordinates and zero elsewhere attain the maximum. The signs are arbitrary.

In particular for $\varphi(z)=(z+\sqrt{z^2+1/4})/2$, take $\psi(z)=z/\sqrt{1+4z^2}$. The maximum increases to $1/4$ as $r$ increases to infinity.

> [!notation]
> - $\chi$, $r$, $a$ — absolute correlation divided by signal strength, weight norm and scaled magnitude on each relevant coordinate at the maximum.
> - $h$, $\psi$ — activation curvature as a function of the squared argument and the centered derivative.

This curve keeps the first two magnitudes equal and all irrelevant entries zero. It varies the third magnitude at fixed norm. The vertical line marks the maximizing allocation among **all** directions.

```figure
id: signed-triple-derivative
title: How a hidden unit divides its weight among three relevant inputs
about: The curve evaluates the absolute derivative correlation from the theorem for the smooth activation. The third magnitude divided by the norm runs from 0 to 1. The first two split the remaining squared norm equally. The control sets the weight norm divided by the square root of the dimension. The vertical line marks equal weights.
x: third magnitude divided by norm | 0 .. 1
y: absolute correlation divided by *β* | 0 .. 0.27
control: q | norm divided by √*d* | 0.2 .. 6 step 0.1 | 1.5
let: b = q * x
let: c = q * sqrt(2 * (1 - x^2))
let: hi = c + b
let: lo = c - b
series: smooth activation | (2*b/sqrt(1+4*b^2)+lo/sqrt(1+4*lo^2)-hi/sqrt(1+4*hi^2))/4
rule: x = 1/sqrt(3) | equal magnitudes
```

## Proof

The constant part of the derivative has zero label correlation. The remaining part $\psi$ is odd, increasing and strictly concave on the positive half-line. Relabel and flip latent coordinates so the target uses the first three and the first three entries of $u=A^\top w/\sqrt d$ satisfy $u_1\ge u_2\ge u_3\ge0$. This preserves the absolute correlation. Put

$$\zeta=u_3,\quad \xi=\sum_{j>3} u_j v_j,\quad D(z)=\psi(z+\zeta)-\psi(z-\zeta)=\int_{z-\zeta}^{z+\zeta}h(q^2)\,\mathrm d q.$$

Taking the difference over $v_3$ and averaging over $v_1,v_2$ gives, by symmetry,

$$4\chi(w)=\left|\mathbb E D(\xi+u_1+u_2)-\mathbb E D(\xi+u_1-u_2)\right|.$$

Both expectations are at most $D(0)$ since $h(q^2)$ is even and decreases with $|q|$.

**A common lower bound.** Set $T=\sqrt{(r^2/d-\zeta^2)/2}$ and $c=2T$. Then $T\ge \zeta$ and

$$\mathbb E(\xi+u_1\pm u_2)^2=\sum_{j>3}u_j^2+(u_1\pm u_2)^2\le c^2.$$

We show $\mathbb E D(Z)\ge D(c)$ whenever $\mathbb E Z^2\le c^2$ and $c\ge2\zeta$. The case $\zeta=0$ is immediate. Otherwise let $P$ be the affine function agreeing with $h$ at $(c-\zeta)^2,(c+\zeta)^2$. By convexity $h-P$ is nonpositive between these arguments and nonnegative outside. Hence for $z\ge0$,

$$\int_{z-\zeta}^{z+\zeta}\big(h(q^2)-P(q^2)\big)\,\mathrm d q
\ge \int_{c-\zeta}^{c+\zeta}\big(h(q^2)-P(q^2)\big)\,\mathrm d q.$$

Indeed the right interval collects the whole negative part on $q\ge0$. The left interval cannot reach the interior of its negative reflection since $z-\zeta\ge-\zeta\ge-(c-\zeta)$. By evenness the bound holds for negative $z$ too. Integrating the affine function shows

$$D(z)\ge D(c)+2\zeta P'(0)(z^2-c^2).$$

The slope is negative, so taking expectations proves the lower bound.

**Equalizing the weights.** It follows that

$$4\chi(w)\le D(0)-D(2T)=2\psi(\zeta)+\psi(2T-\zeta)-\psi(2T+\zeta).$$

For scaled weights $(T,T,\zeta,0,\ldots,0)$ this is an equality by the four-term formula, even without ordering the three magnitudes. Write $s_0=2T+\zeta$. Concavity on the nonnegative half-line bounds the right side by $3\psi(s_0/3)-\psi(s_0)$. This expression is strictly increasing in $s_0>0$ by differentiation. Also

$$s_0\le \sqrt{3(2T^2+\zeta^2)}=3a.$$

Equality requires $T=\zeta$. Since $u_1,u_2\ge \zeta$, this forces all three weights to coincide and all remaining entries to vanish. These weights attain every bound. For the displayed smooth activation, $h(q)=(1+4q)^{-3/2}$ satisfies the hypotheses and $\psi(z)\to1/2$ as $z\to\infty$. ∎

> [!notation]
> - $u$, $\zeta$, $\xi$, $D$ — scaled latent weight, smallest of its three relevant entries after orientation, contribution of the remaining coordinates and difference of derivative values.
> - $q$, $Z$, $T$, $c$, $P$, $s_0$ — integration variable, random argument, equalized magnitude of the first two entries, twice that magnitude, secant function and sum of the three equalized entries.

## Remarks

The comparison uses only the symmetry, independence from the first three signs and second moment of the remaining contribution. A direction that optimizes the one-unit correlation need not optimize a network's final risk. [[Bounding the fastest growing direction by one hidden unit]] explains where the one-unit quantity enters training.
