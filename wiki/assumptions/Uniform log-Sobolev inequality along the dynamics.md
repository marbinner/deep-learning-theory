---
type: assumption
summary: Every proximal Gibbs measure of the first variation satisfies a log-Sobolev inequality with a constant independent of the distribution.
axis: objective
source: "[[nitanda2022convex]]"
locator: "Section 2.1, Assumption 2"
review: draft
---

Let $G$ have first variation $V[\rho]$, let $\tau>0$, and let $\nu_\rho$ be the source's proximal Gibbs distribution at $\rho$, with density proportional to $\exp(-V[\rho](\theta)/\tau)$ with respect to Lebesgue measure on $\mathbb{R}^D$. The condition holds if there is a constant $\kappa_\tau>0$, independent of $\rho$, such that every probability measure $\mu$ on $\mathbb{R}^D$ absolutely continuous with respect to $\nu_\rho$ satisfies the logarithmic Sobolev inequality

$$\operatorname{Ent}(\mu\mid\nu_\rho)\le\frac{1}{2\kappa_\tau}\mathcal{I}(\mu\mid\nu_\rho),\qquad \mathcal{I}(\mu\mid\nu_\rho)=\int_{\mathbb{R}^D}\left\lVert\nabla\log\frac{\mathrm{d}\mu}{\mathrm{d}\nu_\rho}\right\rVert^2\mathrm{d}\mu,$$

where $\operatorname{Ent}$ is relative entropy and $\mathcal{I}$ relative Fisher information.

> [!notation]
> - $G$ — the measure-valued objective.
> - $\rho$ — a probability distribution on the parameter space.
> - $V$ — the first variation of $G$ at a distribution.
> - $\nu$ — the proximal Gibbs measure; a subscript names the distribution at which it is taken.
> - $\tau$ — the temperature of the free energy.
> - $\kappa$ — the log-Sobolev constant of the proximal Gibbs measure; its subscript is the temperature.
> - $\mu$ — a probability measure absolutely continuous with respect to $\nu_\rho$.
> - $\operatorname{Ent}$ — the relative entropy of one measure with respect to another.
> - $\mathcal{I}$ — the relative Fisher information.
> - $D$ — the dimension of the parameter space of one particle.

```quote
Suppose there exists a constant $\alpha>0$ such that for any $q\in\mathcal{P}$, the probability distribution $p_{q}(\theta)\mathrm{d}\theta$ satisfies log-Sobolev inequality with constant $\alpha$, that is, for any smooth function $g:\mathbb{R}^{d}\to\mathbb{R}$, we have

$$\mathbb{E}_{p_{q}}[g^{2}\log g^{2}]-\mathbb{E}_{p_{q}}[g^{2}]\log\mathbb{E}_{p_{q}}[g^{2}]\leq\frac{2}{\alpha}\mathbb{E}_{p_{q}}[\|\nabla g\|_{2}^{2}].$$
```

## Remarks

- The source writes the distribution as `q`, the proximal Gibbs measure as `p_q`, the log-Sobolev constant as `\alpha`, the temperature as `\lambda`, and its test function as `g`; here they are $\rho$, $\nu_\rho$, $\kappa_\tau$ and $\tau$, and the test function is not named separately.
- [[chizat2022mean]], Assumption 3, states the same uniform inequality for the measures proportional to $\exp(-V[\rho]/\tau)$ over all $\rho$, which is the form used in the exponential convergence theorem and in the annealed theorem. The source recalls two sufficient criteria: a lower bound on the Hessian in the state variable (Bakry–Émery), and a bounded perturbation of a measure satisfying the inequality with a constant reduced by the exponential of the oscillation of the perturbation (Holley–Stroock).
- In the linear case $G(\rho)=\int V\,\mathrm{d}\rho$ this is the ordinary log-Sobolev inequality of the Gibbs measure proportional to $\exp(-V/\tau)$; in the nonlinear case it is assumed uniformly along the family of proximal Gibbs measures.
