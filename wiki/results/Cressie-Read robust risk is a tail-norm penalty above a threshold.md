---
type: result
summary: For a Cressie-Read divergence ball with exponent above one, the worst-case risk equals the infimum over a threshold of the threshold plus a constant times the tail norm of the loss above it.
rigor: proved
kind: lemma
provenance: published
source: "[[duchi2021learning]]"
locator: "Section 2, Lemma 1, Equation (8)"
assumes: ["[[Distributionally robust optimization (definition)]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
uses: ["[[Cressie-Read divergence]]", "[[Distributionally robust optimization (definition)]]"]
about: ["[[Distributionally robust optimization]]"]
review: draft
---

Let $P$ be a probability distribution on the data space, let $\kappa\in(1,\infty)$, let $\kappa_\star=\kappa/(\kappa-1)$, and let $\rho>0$. With the [[Cressie-Read divergence]] $D_{g_\kappa}$ and
$$c_\kappa(\rho)=\left(1+\kappa(\kappa-1)\rho\right)^{1/\kappa},$$
define the worst-case risk over the divergence ball
$$\mathcal{R}_\kappa(\theta;P)=\sup_{Q\ll P}\left\{\mathbb{E}_{(x,y)\sim Q}[\ell(\theta;(x,y))]:D_{g_\kappa}(Q\Vert P)\le\rho\right\}.$$
Then for every model $\theta$,
$$\mathcal{R}_\kappa(\theta;P)=\inf_{\tau\in\mathbb{R}}\left\{c_\kappa(\rho)\left(\mathbb{E}_{(x,y)\sim P}\left[\left(\ell(\theta;(x,y))-\tau\right)_+^{\kappa_\star}\right]\right)^{1/\kappa_\star}+\tau\right\},$$
where the subscript plus denotes the positive part, $\max\{\ell-\tau,0\}$.

```quote
#### Lemma 1 .

For any probability $P$ on $(\mathcal{X},\mathcal{A})$,
$k\in(1,\infty)$, $k_{*}=k/(k-1)$, any
$\rho>0$, and $c_{k}(\rho):=(1+k(k-1)\rho)^{\frac{1}{k}}$,
we have for all $\theta\in\Theta$

$$\mathcal{R}_{k}(\theta;P)=\inf_{\eta\in\mathbb{R}}\left\{c_{k}(\rho)\mathbb{E}_{P}\left[\left({\ell(\theta;X)-\eta}\right)_{+}^{k_{*}}\right]^{\frac{1}{k_{*}}}+\eta\right\}.$$

(8)
```

```figure
id: cressie-read-worst-case-risk
title: The Cressie-Read worst-case risk against the probability *p* of the high loss
about: An instance of the tail-norm identity of Lemma 1, Equation (8) of Duchi and Namkoong, Learning models with uniform performance via distributionally robust optimization (2021), drawn for a two-point loss that takes the value one with probability *p* and zero otherwise, so that the expected loss under *P* is *p* and the worst-case risk is the infimum over the threshold *τ* of *c*ₖ(*ρ*) times the *L*^*k*⋆ norm of the positive part of the loss above *τ*, plus *τ*. The infimum is computed at every point by finding the zero of the derivative of the expression in *τ*; where the minimizing threshold lies at the largest loss, the risk is that loss, one. The exponent *κ* runs from 1.2 to 5 and the radius *ρ* from 0.1 to 3, both the figure's own choice; *p* is drawn from 0 to 0.5, past which the worst-case risk is one at every shown setting. At the defaults *κ* = 2 and *ρ* = 1 the curve is the mean *p* plus the square root of 2*ρ* times the variance *p*(1 − *p*), until it reaches one.
x: probability *p* of the loss one | 0 .. 0.5
y: worst-case risk | 0 .. 1.05
control: kappa | exponent *κ* | 1.2 .. 5 step 0.1 | 2
control: rho | radius *ρ* | 0.1 .. 3 step 0.1 | 1
let: ks = kappa / (kappa - 1)
let: cc = (1 + kappa * (kappa - 1) * rho) ^ (1 / kappa)
let: sat = cc * x ^ (1 / ks) >= 1
let: tstar = root(t, -10, 0.999999, 1 - cc * ((1 - x) * max(-t, 0) ^ ks + x * max(1 - t, 0) ^ ks) ^ (1 / ks - 1) * ((1 - x) * max(-t, 0) ^ (ks - 1) + x * max(1 - t, 0) ^ (ks - 1)))
let: val = cc * ((1 - x) * max(-tstar, 0) ^ ks + x * max(1 - tstar, 0) ^ ks) ^ (1 / ks) + tstar
series: worst-case risk | if(sat, 1, val)
series: mean *p* | x | grey
```

> [!notation]
> - $D$ — the Cressie-Read divergence from $Q$ to $P$, with convex function $g_\kappa$.
> - $g$ — the convex function of the Cressie-Read divergence, parameterized by $\kappa$.
> - $P$ — a probability distribution on the data space.
> - $Q$ — a probability distribution on the data space.
> - $\rho$ — the radius of the Cressie-Read divergence ball.
> - $\kappa$ — the exponent of the Cressie-Read divergence, a number greater than one; the source writes it `k`.
> - $\kappa_\star$ — the conjugate exponent $\kappa/(\kappa-1)$.
> - $c_\kappa(\rho)$ — the constant $(1+\kappa(\kappa-1)\rho)^{1/\kappa}$ multiplying the tail norm.
> - $\tau$ — the threshold at which the loss is truncated in the tail norm; the source writes it `\eta`.
> - $\mathcal{R}_\kappa(\theta;P)$ — the worst-case expected loss over the Cressie-Read ball.

## Proof

The source proves Lemma 1 in Appendix A.1. It starts from the dual representation of the worst-case risk over an f-divergence ball (Proposition 1) and minimizes over the nonnegative scalar multiplier, which yields the constant $c_\kappa(\rho)$ and leaves the scalar threshold as the only dual variable.

## Remarks

- The identity gives the tail interpretation of DRO over an f-divergence ball: the worst-case risk charges only the losses above a threshold $\tau$, with an $L^{\kappa_\star}$ norm, and adds $\tau$. The threshold is chosen to minimize the bound.
- In the source the parameter is `k\in(1,\infty)` for this lemma; the formula is an infimum over `\eta\in\mathbb{R}` for each fixed $\theta$. It does not by itself give a tractable optimization algorithm for a nonconvex model, but the dual form is convex in $(\theta,\tau)$ when $\theta\mapsto\ell(\theta;(x,y))$ is convex (source, remarks after Proposition 1).
- The source's notation writes the parameter domain as `\Theta`, the random example as `X`, the exponent as `k` and the threshold as `\eta`; this note translates them to the model class of [[Distributionally robust optimization (definition)]], the example $(x,y)$, the exponent $\kappa$ and the threshold $\tau$. As the source discusses, as $\kappa$ grows the divergence ball shrinks and the worst-case risk becomes less conservative; the $\kappa=1$ limit is the Kullback-Leibler divergence and the $\kappa=2$ case is the scaled chi-squared divergence.
