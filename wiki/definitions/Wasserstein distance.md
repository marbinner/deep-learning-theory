---
type: definition
kind: quantity
summary: The minimum cost of transporting one probability distribution into another, the cost of a unit of mass being the distance it moves raised to a power; the geometry in which a Wasserstein gradient flow is a gradient flow.
source: "[[chizat2018global]]"
locator: "Appendix A.1"
review: draft
---

The **$q$-Wasserstein distance** between two probability distributions $\mu$ and $\nu$ on a space $\mathcal{X}$ is the cheapest way of moving the mass of $\mu$ onto $\nu$, where moving a unit of mass a distance costs that distance raised to the power $q$. Formally, a **coupling** of $\mu$ and $\nu$ is a probability distribution $\gamma$ on the product space $\mathcal{X} \times \mathcal{X}$ whose first marginal is $\mu$ and whose second marginal is $\nu$, and the distance is the $q$-th root of the smallest expected cost of a coupling,

$$W_2(\mu, \nu) = \left( \inf_{\gamma} \int \lVert \xi - \zeta \rVert^2 \, \gamma(\mathrm{d}\xi, \mathrm{d}\zeta) \right)^{1/2} ,$$

the infimum over all couplings $\gamma$ of $\mu$ and $\nu$. The case $q = 2$ is the distance $W_2$ of this wiki, and the set of distributions with finite second moment endowed with $W_2$ is a complete metric space.

> [!notation]
> - $q$ — the exponent of the cost: the distance is the $q$-th root of the minimal expected cost per unit of mass.
> - $\mu$, $\nu$ — the two probability distributions whose distance is taken.
> - $\xi$ — a point of the space the distributions live on, where mass sits in $\mu$.
> - $\zeta$ — a second point of the same space, where the mass from $\xi$ is moved in $\nu$.
> - $\gamma$ — a coupling of $\mu$ and $\nu$: a joint distribution with $\mu$ and $\nu$ as its two marginals.

```quote
The $p$-Wasserstein distance between two probability measures $\mu,\nu\in\mathcal{P}(\mathbb{R}^{d})$ is defined as $$W_{p}(\mu,\nu):=\left(\min\int|y-x|^{p}d\gamma(x,y)\right)^{1/p}$$ where the minimization is over the set of probability measures $\gamma\in\mathcal{P}(\mathbb{R}^{d}\times\mathbb{R}^{d})$ such that the marginal on the first factor $\mathbb{R}^{d}$ is $\mu$ and is $\nu$ on the second factor.
```

## Remarks

- A coupling is a plan for moving mass: the mass at $\xi$ that the plan sends to $\zeta$ is $\gamma(\mathrm{d}\xi, \mathrm{d}\zeta)$, and the integral is the average cost of the plan. The distance is the cost of the cheapest plan.
- The source writes the exponent as `p` and the points as `x`, `y`; this note writes them as $q$ and $\xi$, $\zeta$, because `p` and `x` already have other meanings in the wiki.
- $W_2$ is stronger than weak convergence: a sequence converges in $W_2$ if and only if its integrals against every continuous function of at most quadratic growth converge to the integrals of the limit against that function ([[chizat2018global]], Appendix A.1, which notes the criterion is stronger than weak convergence). This is what makes it the right distance for a limit of empirical distributions of particles.
- The distance depends only on the two marginals and the cost; it says nothing about how the mass is moved once it arrives. This is what makes the geometry of the space of distributions, and not the geometry of the parameter space, the stage for a [[Wasserstein gradient flow]].
