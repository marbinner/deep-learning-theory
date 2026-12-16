---
type: assumption
summary: The measure-valued objective is convex under mixtures and has a smooth first variation with uniform quadratic growth and a finite Gibbs normalizer at the problem temperature.
axis: objective
source: "[[nitanda2022convex]]"
locator: "Section 2.1, Assumption 1"
review: draft
---

Let $G$ be a functional on probability density functions with respect to Lebesgue measure on $\mathbb{R}^D$ whose entropy and second moment are well-defined. The objective satisfies the condition if:

- $G$ is convex under mixtures: $G((1-\alpha)\rho+\alpha\rho')\le(1-\alpha)G(\rho)+\alpha G(\rho')$ for all distributions $\rho,\rho'$ and $\alpha\in[0,1]$;
- $G$ admits a first variation $V[\rho]$, a function of the particle parameter such that
$$\lim_{\varepsilon\downarrow0}\frac{1}{\varepsilon}\bigl(G((1-\varepsilon)\rho+\varepsilon\rho')-G(\rho)\bigr)=\int_{\mathbb{R}^D}V[\rho](\theta)\,(\rho'-\rho)(\mathrm{d}\theta)$$
for every $\rho'$;
- the function $\theta\mapsto V[\rho](\theta)$ is smooth, $V[\rho](\theta)=O(1+\lVert\theta\rVert^2)$ uniformly over $\rho$, and the normalizing constant $Z_\tau(\rho)=\int_{\mathbb{R}^D}\exp(-V[\rho](\theta)/\tau)\,\mathrm{d}\theta$ is finite at the temperature $\tau$ of the problem.

The source's functional derivative is the same function as the first variation $V[\rho]$ up to an additive constant.

> [!notation]
> - $G$ — the measure-valued objective.
> - $\rho$ — a probability density on the parameter space $\mathbb{R}^D$; primes denote a second density.
> - $V$ — the first variation of $G$ at a distribution.
> - $D$ — the dimension of the parameter space of one particle.
> - $\tau$ — the temperature of the free energy.
> - $Z$ — the normalizing constant of the proximal Gibbs weight; its subscript is the temperature.
> - $\varepsilon$ — a scalar tending to zero in the definition of the first variation.
> - $\alpha$ — the mixture weight in the convexity inequality.

```quote
For a functional $F:\mathcal{P}\to\mathbb{R}$ and any $q\in\mathcal{P}$, assume the functional derivative $\frac{\delta F}{\delta q}(q)(\theta)$ exists and is smooth in $\theta$. Moreover, assume $|Z(q)|<\infty$, $\frac{\delta F}{\delta q}(q)(\theta)=O(1+\|\theta\|_{2}^{2})$ uniformly over $\mathcal{P}$, and $F$ is a convex functional, that is, (3) holds for any $q,q^{\prime}\in\mathcal{P}$.
```

## Remarks

- The source writes the objective as `F`, the density as `q`, the functional derivative as `\delta F/\delta q`, and its temperature as `\lambda`; here they are $G$, $\rho$, $V[\rho]$ and $\tau$. Boundedness below is recorded separately in [[Bounded below measure-valued objective]], following [[hu2021mean]], Assumption 2.1; it is needed for the free-energy characterization of the minimizer and is automatic when the objective is a non-negative loss plus a non-negative penalty.
- The smoothness of the first variation needed for the gradient-flow and convergence arguments is made explicit in [[Bounded Lipschitz gradient of the first variation]], following [[hu2021mean]], Assumption 2.7, and [[chizat2022mean]], Assumption 1.
