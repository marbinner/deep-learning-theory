---
type: definition
kind: quantity
summary: The least expected distance in the metric of the space for moving the mass of one distribution onto another, equivalently the largest difference of expectations over one-Lipschitz functions.
source: "[[gibbs2002choosing]]"
locator: "Section 2, Wasserstein metric"
review: draft
---

Let $\mu$ and $\nu$ be probability measures on a separable metric space $\mathcal{M}$ with metric $\rho$. A **coupling** of $\mu$ and $\nu$ is a probability measure $\gamma$ on $\mathcal{M} \times \mathcal{M}$ whose first marginal is $\mu$ and whose second marginal is $\nu$. The **Wasserstein distance of order one** is

$$W_1(\mu,\nu) = \inf_{\gamma} \int \rho(\xi, \zeta) \,\gamma(\mathrm{d}\xi, \mathrm{d}\zeta),$$

the infimum over all couplings $\gamma$. It is also the Kantorovich-Rubinstein norm

$$W_1(\mu,\nu) = \sup_{h} \left\lvert \int h \,\mathrm{d}\mu - \int h \,\mathrm{d}\nu \right\rvert ,$$

where the supremum is over functions $h$ satisfying $\lvert h(\xi) - h(\zeta)\rvert \le \rho(\xi,\zeta)$ for all $\xi$ and $\zeta$.

```quote
For any separable metric space, this is equivalent to

(3)

$$d_{W}(\mu,\nu):=\sup\left\{\left|\int h\ d\mu-\int h\ d\nu\right|:\|h\|_{L}\leq 1\right\},$$

the supremum being taken over all $h$ satisfying the Lipschitz
condition $|h(x)-h(y)|\leq d(x,y)$, where $d$ is the metric on
$\Omega$.

- (3)

The Wasserstein metric assumes values in $[0,\mbox{diam}(\Omega)]$,
where $\mbox{diam}(\Omega)$ is the diameter of the metric space $(\Omega,d)$.
This metric metrizes weak convergence on spaces of bounded diameter,
as is evident from Theorem 2 below.

- (4)

By the Kantorovich-Rubinstein theorem, the Kantorovich metric
is equal to the Wasserstein metric:

$$d_{W}(\mu,\nu)=\inf_{J}\{\mbox{\bf E}[d(X,Y)]:\mathcal{L}(X)=\mu,\mathcal{L}(Y)=\nu\},$$

where the infimum is taken over all joint distributions $J$ with
marginals $\mu,\nu$. See ?.
```

> [!notation]
> - $W_1$ — the Wasserstein distance of order one: the minimal transport cost with the ground distance itself.
> - $\mu$, $\nu$ — the two probability measures whose distance is taken.
> - $\gamma$ — a coupling of $\mu$ and $\nu$.
> - $\mathcal{M}$ — the metric space on which the two measures are defined.
> - $\rho$ — the metric of the space.
> - $\xi$, $\zeta$ — points of the space, where mass sits in $\mu$ and where it is moved to in $\nu$.
> - $h$ — a function on the space that is one-Lipschitz, used in the dual formula.

## Remarks

- The source writes the metric `d_W` and uses it for the distance of order one, with the metric of the space as the cost. This note calls it $W_1$; the [[Wasserstein distance]] of the wiki is the distance of order two, whose cost is the squared distance and whose definitions and uses are those of optimal transport.
- The source's equivalent formula writes the infimum as an expectation over a joint distribution of two random variables with laws $\mu$ and $\nu$; it is the same coupling formula here.
- By Theorem 4 of the source, $W_1$ is bounded above by the diameter times the [[Total variation distance]] and, on a finite space, bounded below by the smallest distance between distinct points times the total variation distance.
