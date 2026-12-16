---
type: assumption
summary: Every proximal Gibbs distribution satisfies a log-Sobolev inequality with a constant that does not depend on the density, which bounds the KL divergence to it by the Fisher information.
axis: objective
source: "[[nitanda2022convex]]"
locator: "Assumption 2"
review: draft
---

There is a constant $\alpha > 0$ that does not depend on the density $q$ such that the [[Proximal Gibbs distribution (definition)|proximal Gibbs distribution]] $s_q$ of every density satisfies a log-Sobolev inequality with constant $\alpha$: for every smooth $g$,

$$\mathbb{E}_{s_q}[g^2 \log g^2] - \mathbb{E}_{s_q}[g^2]\,\log\mathbb{E}_{s_q}[g^2] \le \frac{2}{\alpha}\,\mathbb{E}_{s_q}\left[\lVert \nabla g \rVert_2^2\right].$$

Setting $g = \sqrt{q/s_q}$ turns the inequality into a bound on the KL divergence between a density and its proximal Gibbs distribution:

$$\operatorname{KL}(q \,\lVert\, s_q) \le \frac{1}{2\alpha}\,\mathbb{E}_q\left[\left\lVert \nabla \log \frac{q}{s_q} \right\rVert_2^2\right],$$

which is what the entropy production of the dynamics is measured against.

> [!notation]
> - $\alpha$ — the log-Sobolev constant of the proximal Gibbs distributions: the same for every density, and it sets the rate at which the entropy-regularized objective decreases along the [[Mean-field Langevin dynamics (definition)|mean-field Langevin dynamics]].
> - $g$ — a smooth function of the parameter over which the log-Sobolev inequality is stated; the choice $g = \sqrt{q/s_q}$ gives the KL bound above.
> - $s_q$ — the proximal Gibbs distribution of the density $q$: a function of the density and of the parameter, built from the functional derivative of the risk at $q$. The convexity of the risk is [[The functional is convex]].
> - $c$ — the constant of the log-Sobolev inequality in Example A of the source: a density whose potential has a Hessian at least $c$ times the identity satisfies the inequality with constant $c$; for the standard Gaussian $c = 1$.

```quote
#### Assumption 2 (Log-Sobolev inequality) .

Suppose there exists a constant $\alpha>0$ such that for any $q\in\mathcal{P}$, the probability distribution $p_{q}(\theta)\mathrm{d}\theta$ satisfies log-Sobolev inequality with constant $\alpha$, that is, for any smooth function $g:\mathbb{R}^{d}\to\mathbb{R}$, we have

$$\mathbb{E}_{p_{q}}[g^{2}\log g^{2}]-\mathbb{E}_{p_{q}}[g^{2}]\log\mathbb{E}_{p_{q}}[g^{2}]\leq\frac{2}{\alpha}\mathbb{E}_{p_{q}}[\|\nabla g\|_{2}^{2}].$$

Under Assumption 2, by setting $g=\sqrt{q/p_{q}}$, we get

$$\mathrm{KL}(q\|p_{q})\leq\frac{1}{2\alpha}\mathbb{E}_{q}\left[\left\|\nabla\log\frac{q}{p_{q}}\right\|_{2}^{2}\right].$$
```

## Remarks

- The constant is the same for every density: the inequality has to hold for the whole family of proximal Gibbs distributions, not one of them, and that is what makes the rate of [[The mean-field Langevin dynamics decreases the entropy-regularized objective at an exponential rate]] depend on $\alpha$ alone.
- A strongly log-concave density satisfies the log-Sobolev inequality with a constant the source gives: its Example A (Bakry–Émery) states that a density whose potential has a Hessian at least $c$ times the identity satisfies the inequality with constant $c$, which for the standard Gaussian is $c = 1$. The source derives the assumption for two-layer mean-field networks whose proximal Gibbs distributions have a potential that is the sum of a strongly concave quadratic — from the $\ell_2$ regularizer — and a bounded perturbation — from the loss — so the Holley–Stroock perturbation lemma gives the inequality ([[nitanda2022convex]], Section 2.3 and Appendix A.1).
- [[suzuki2023convergence]] states the condition for the particle system of the discretized dynamics (its Assumption 3, which requires the log-Sobolev inequality of the minimizer $\mu^\star$ as well as of the proximal Gibbs measures, for every set of particles), and verifies it for bounded first variations of the loss and a strongly convex regularizer (its Theorem 1); two-layer networks with bounded neurons and a smooth loss are its Example 1, verified in its Appendix A(i).