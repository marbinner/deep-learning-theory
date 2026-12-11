---
type: assumption
summary: The coupling of the source and target points is an optimal transport plan between the two endpoint distributions, with the regularity properties the source assumes.
axis: data
source: "[[tong2023improving]]"
locator: "Section 3.2.3, Eq. (17)"
review: draft
---

In conditional flow matching with a pair of endpoints, let $q_0$ be the source distribution and $q_1$ the target distribution. Suppose the coupling $q(z)$ of the conditioning variable $z = (x_0, x_1)$ is an optimal transport plan between $q_0$ and $q_1$ that achieves the infimum of the static optimal transport cost,

$$W(q_0, q_1)_2^2 = \inf_{\pi \in \Pi} \int_{\mathbb{R}^d \times \mathbb{R}^d} \lVert x - y \rVert^2 \,\pi(\mathrm{d}x, \mathrm{d}y),$$

which is Eq. (6) of the source, with the Euclidean cost $\lVert x - y \rVert$ squared and $\Pi$ the set of joint distributions on $\mathbb{R}^d \times \mathbb{R}^d$ with marginals $q_0$ and $q_1$; and that $q_0$, $q_1$ and the plan have the regularity properties the source assumes for its Proposition 3.4.

```quote
we propose to set $q(z)$ to be the 2-Wasserstein optimal transport map $\pi$ achieving the infimum in (6), namely, [...] $$q(z)\coloneqq\pi(x_{0},x_{1}).$$
```

> [!notation]
> - $q$ — the distribution that the conditional paths are mixed over: the data sample $x_1$, or, with a pair of endpoints, the coupling of the source and target points.
> - $z$ — the conditioning variable of conditional flow matching: the pair of a source point and a target point, drawn jointly from the coupling.
> - $\Pi$ — the set of joint distributions on $\mathbb{R}^d \times \mathbb{R}^d$ whose marginals are $q_0$ and $q_1$: the couplings over which the static optimal transport cost is infimized.

## Remarks

- The assumption replaces the independent coupling $q(z) = q(x_0) q(x_1)$ of the basic form of conditional flow matching; with the independent coupling the marginal path approaches the convolved endpoints as the noise vanishes, and with this coupling it approaches the dynamic optimal transport path (the statement [[OT coupling makes the flow matching path optimal transport in the small-noise limit]]).
- When the data is large, the exact plan is computationally infeasible and the source uses a minibatch approximation; the statement above is about the exact plan.