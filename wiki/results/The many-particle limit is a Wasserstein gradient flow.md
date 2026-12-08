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

Let $\mathcal{W}\subseteq\mathbb{R}^D$ be the parameter space, let $\Phi:\mathcal{W}\to\mathcal{F}$ map a parameter to a feature vector in a Hilbert space, let $R$ be the population risk, and let $G:\mathcal{W}\to\mathbb{R}$ be a regularizer. Define the measure-valued objective

$$F(\rho)=R\left(\int_\mathcal{W} \Phi(\theta)\,\rho(\mathrm{d}\theta)\right)+\int_\mathcal{W} G(\theta)\,\rho(\mathrm{d}\theta) .$$

For $m$ particles with parameters $\theta_1,\dots,\theta_m$, let $\hat\rho_m$ be their empirical distribution and let the particles follow the gradient flow of

$$F_m(\theta_1,\dots,\theta_m)=F(\hat\rho_m) .$$

Assume that $R$ is differentiable with a differential that is Lipschitz on bounded sets and bounded on sublevel sets, that $\Phi$ is differentiable, that $G$ is semiconvex, and that the derivatives of $\Phi$ and $G$ are locally Lipschitz with at most linear growth. Assume also that the particle flows are initialized in a set $Q\subseteq\mathcal{W}$ from the nested family of Assumption 2.1 of the source. If the initial empirical distributions $\hat\rho_{m,0}$ converge in the 2-Wasserstein distance $W_2$ to a distribution $\rho_0$, then, as $m\to\infty$, the empirical distributions $\hat\rho_{m,t}$ converge to the unique Wasserstein gradient flow $\rho_t$ of $F$ starting from $\rho_0$.

> [!notation]
> - $\mathcal{W}$ — the parameter space of one particle.
> - $Q$ — a member of the nested family of closed convex sets from Assumption 2.1 of the source, inside which the particle flows are initialized.
> - $\Phi(\theta)$ — the feature vector contributed by a particle with parameter $\theta$.
> - $G(\theta)$ — the regularizer evaluated at a particle with parameter $\theta$.
> - $F(\rho)$ — the measure-valued objective at the distribution $\rho$; $F_m$ is the same objective for the empirical distribution of $m$ particles.
> - $W_2$ — the 2-Wasserstein distance between two probability distributions.

## Proof

In the source, Appendix B, by the theory of gradient flows in the space of probability measures. The velocity field of the particle flow is the minimal-norm subgradient of $F'(\rho)$, and the empirical distribution satisfies the continuity equation with this field; passing to the limit gives the Wasserstein gradient flow.

## Remarks

The source writes the measure as `μ` and the feature map as `Φ`. This note uses $\rho$ for the distribution, to match the definition of the mean-field limit.

The theorem is the convergence step behind the mean-field limit of a two-layer network. It does not by itself say that the limit is a global minimizer of $F$; that is a separate statement about the long-time behaviour of the flow.