---
type: result
summary: The many-particle limit of the particle gradient flow of a measure-valued objective is its Wasserstein gradient flow.
rigor: proved
kind: theorem
provenance: published
source: "[[chizat2018global]]"
locator: "Theorem 2.6"
uses: ["[[Mean-field limit (definition)]]"]
review: draft
---

Let $\mathcal{W}$ be the closure of a convex open subset of $\mathbb{R}^D$; this is the parameter space, the domain $\Omega$ of the source. Let $\Phi:\mathcal{W}\to\mathcal{F}$ map a parameter to a feature vector in the separable Hilbert space $\mathcal{F}$, let $R$ be the loss, and let $V:\mathcal{W}\to\mathbb{R}$ be the regularizer of the lifted problem, which the lifting of the source's original regularizer replaces (the lifting takes $\Phi(w,\theta)=w\,\varphi(\theta)$ and $V(w,\theta)=|w|$). Define the measure-valued objective

$$F(\rho)=R\left(\int_\mathcal{W} \Phi(\theta)\,\rho(\mathrm{d}\theta)\right)+\int_\mathcal{W} V(\theta)\,\rho(\mathrm{d}\theta) .$$

For $m$ particles with parameters $\theta_1,\dots,\theta_m$, let $\hat\rho_m$ be their empirical distribution and let the particles follow the gradient flow of

$$F_m(\theta_1,\dots,\theta_m)=F(\hat\rho_m) .$$

Assume Assumptions 2.1 of the source: $\mathcal{W}$ is the closure of a convex open set; $R$ is differentiable with a differential that is Lipschitz on bounded sets and bounded on sublevel sets; $\Phi$ is Fréchet differentiable and $V$ is semiconvex; and there is a family $(Q_r)_{r>0}$ of nested nonempty closed convex subsets of $\mathcal{W}$ such that the set of points within distance $r'$ of $Q_r$ lies in $Q_{r+r'}$ for all $r,r'>0$, on which $\Phi$ and $V$ are bounded, $d\Phi$ is Lipschitz on each $Q_r$, and the norms of $d\Phi$ and of $\partial V$ are bounded on $Q_r$ by a constant that grows at most linearly in $r$ (Assumption 2.1-(iii)-(a)-(c)). Assume also that the particle flows are initialized in a set $Q_{r_0}\subseteq\mathcal{W}$ of that family. If the initial empirical distributions $\hat\rho_{m,0}$ converge in the 2-Wasserstein distance $W_2$ to a distribution $\rho_0$, then, as $m\to\infty$, the empirical distributions $\hat\rho_{m,t}$ converge to the unique Wasserstein gradient flow $\rho_t$ of $F$ starting from $\rho_0$.

```quote
#### Theorem 2.6 (Many-particle limit) .

Consider $(t\mapsto\mathbf{u}_{m}(t))_{m\in\mathbb{N}}$ a sequence of classical gradient flows for $F_{m}$ initialized in a set $Q_{r_{0}}\subset\Omega$. If $\mu_{m,0}$ converges to some $\mu_{0}\in\mathcal{P}_{2}(\Omega)$ for the Wasserstein distance $W_{2}$, then $(\mu_{m,t})_{t}$ converges, as $m\to\infty$, to the unique Wasserstein gradient flow of $F$ starting from $\mu_{0}$.
```

> [!notation]
> - $\mathcal{W}$ — the parameter space of one particle.
> - $Q$ — a member of the nested family of closed convex sets of Assumption 2.1 of the source; the flows are initialized in $Q_{r_0}$, $r_0$ its radius.
> - $r$ — the radius of a sphere centred at the origin.
> - $\Phi(\theta)$ — the feature vector contributed by a particle with parameter $\theta$.
> - $V(\theta)$ — the regularizer of the lifted problem, evaluated at the parameter $\theta$; the lifting replaces the source's original regularizer by $V$.
> - $F(\rho)$ — the measure-valued objective at the distribution $\rho$; $F_m$ is the same objective for the empirical distribution of $m$ particles.
> - $W_2$ — the 2-Wasserstein distance between two probability distributions.

## Proof

In the source, Appendix B.3, a direct proof of Theorem 2.6 (the source notes that it gives an independent argument for the existence of Wasserstein gradient flows, by a discretization in space rather than the classical one in time): the particle paths stay in a set $Q_r$ on a small time interval $[0,t_r]$ (Step (i)); the empirical distributions are equicontinuous in $W_2$ and a subsequence converges weakly to a limit curve (Step (ii)); the limit curve satisfies the continuity equation of Definition 2.4 (Step (iii)); and $t_r\to\infty$, with uniqueness from Proposition 2.5 (Step (iv)).

## Remarks

The source writes the measure as `μ` and the feature map as `Φ`. This note uses $\rho$ for the distribution, to match the definition of the mean-field limit.

The theorem is the convergence step behind the mean-field limit of a two-layer network. It does not by itself say that the limit is a global minimizer of $F$; that is a separate statement about the long-time behaviour of the flow.