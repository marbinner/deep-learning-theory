---
type: result
summary: In a two-component Gaussian mixture with one shared variance, equal-norm means and unequal weights, the weaker mode has an attraction basin that stays fixed for every guidance strength.
rigor: proved
kind: theorem
provenance: published
source: "[[jin2025stagewise]]"
locator: "Theorem 3.3"
assumes: ["[[Standard Gaussian unconditional distribution]]", "[[Conditional Gaussian mixture with one shared isotropic variance]]", "[[Linear-decay Gaussian forward process]]", "[[Classifier-free guidance of a diffusion flow with exact scores]]"]
independent-of: [target, initialization, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Effect of guidance on diversity]]"]
review: draft
---

Consider a two-component conditional Gaussian mixture with one shared isotropic variance,
$$q(u\mid c)=\rho_1\mathcal{N}(u;\mu_1,\varsigma^2 I_d)+\rho_2\mathcal{N}(u;\mu_2,\varsigma^2 I_d), \qquad \lVert\mu_1\rVert=\lVert\mu_2\rVert, \quad \rho_1<\rho_2,$$
under [[Linear-decay Gaussian forward process|the linear-decay forward process]] and [[Classifier-free guidance of a diffusion flow with exact scores|exact-score classifier-free guidance]] of strength $\gamma\ge 1$. Under the mild assumptions of the source, there are a time $\tau_0\in(0,1)$ and a region $U_0$ that depends only on $(\rho_k,\mu_k,\varsigma)$ and not on $\gamma$, such that if $u_{\tau_0}\in U_0$ and $u_\tau$ follows the guided probability-flow ODE on $[0,\tau_0]$, then for every $\tau\in[0,\tau_0]$

$$\rho_1\mathcal{N}\bigl(u_\tau;(1-\tau)\mu_1;(\tau^2+(1-\tau)^2\varsigma^2)I_d\bigr)>\rho_2\mathcal{N}\bigl(u_\tau;(1-\tau)\mu_2;(\tau^2+(1-\tau)^2\varsigma^2)I_d\bigr).$$

Thus trajectories that enter the weaker mode's region remain assigned to the weaker component for all later times, whatever the guidance strength.

```quote
Consider a two-component Gaussian mixture

$$p_{0}({\bm{x}}\mid y)=\pi_{1}\,\mathcal{N}({\bm{x}};{\bm{\mu}}_{1},\sigma^{2}{\mathbf{I}})+\pi_{2}\,\mathcal{N}({\bm{x}};{\bm{\mu}}_{2},\sigma^{2}{\mathbf{I}}),\quad\|{\bm{\mu}}_{1}\|=\|{\bm{\mu}}_{2}\|,\;\pi_{1}<\pi_{2}.$$

Under some mild assumptions, there exist $t_{s_{2}}\in(0,1)$ and an $\omega$-independent region $U_{s_{2}}\subset\mathbb{R}^{d}$,
depending only on $(\pi_{k},{\bm{\mu}}_{k},\sigma)$, such that for any $\omega\geq 1$,
if ${\bm{x}}_{t_{s_{2}}}\in U_{s_{2}}$ and ${\bm{x}}_{t}$ follows the CFG probability flow ODE equation 6 on $[0,t_{s_{2}}]$, then

$$\pi_{1}\,\mathcal{N}\!\big({\bm{x}}_{t};(1-t){\bm{\mu}}_{1},\,(t^{2}+(1-t)^{2}\sigma^{2}){\mathbf{I}}\big)>\pi_{2}\,\mathcal{N}\!\big({\bm{x}}_{t};(1-t){\bm{\mu}}_{2},\,(t^{2}+(1-t)^{2}\sigma^{2}){\mathbf{I}}\big)\quad\forall\,t\in[0,t_{s_{2}}].$$
```

> [!notation]
> - $u$ — a state of the guided probability-flow trajectory at diffusion time $\tau$. The source writes `$x_t$`.
> - $\tau$ — the diffusion time, with data at $0$ and the Gaussian prior at $1$. The source writes `$t$`.
> - $c$ — the conditioning value.
> - $q$ — the conditional data density.
> - $\rho_k$ — the weight of component $k$; the source writes `$\pi_k$`.
> - $\mu_k$ — the mean of component $k$.
> - $\varsigma$ — the common component standard deviation; the source writes `$\sigma$`.
> - $\gamma$ — the classifier-free guidance strength; the source writes `$\omega$`.
> - $U_0$ — the $\gamma$-independent region of states at time $\tau_0$ that lead to the weaker mode; the source writes `$U_{s_2}$`.

## Proof

The source proves Theorem 3.3 in Appendix C.2.

## Remarks

The theorem says that guidance does not remove the weaker mode's basin; the source separately argues through [[Early guidance pulls trajectories toward the scaled class mean]] that guidance changes how many trajectories reach that basin. Both modes share the variance $\varsigma^2 I_d$, so the result does not compare modes of different widths.

