---
type: assumption
summary: Both endpoint distributions have bounded support, and the optimal transport map between them under the squared distance is continuous.
axis: data
source: "[[pooladian2023multisample]]"
locator: "Assumptions (A1) and (A2)"
review: draft
---

Let $q_0$ and $q_1$ be the two endpoint distributions on $\mathbb{R}^d$. Their supports are bounded, so that $\lVert w \rVert \le C$ for every $w$ in either support, and $q_0$ has a density for which the optimal transport map $T$ between $q_0$ and $q_1$ under the squared distance is continuous.

```quote
(A1) The distributions $q_{0}$ and $q_{1}$ over $\mathbb{R}^{d}$ have bounded supports, i.e. there exists $C>0$ such that for any $x\in\mathrm{supp}(q_{0})\cup\mathrm{supp}(q_{1})$, $\|x\|\leq C$. [...] (A2) $q_{0}$ admits a density and the optimal transport map $T$ between $q_{0}$ and $q_{1}$ under the quadratic cost is continuous.
```

> [!notation]
> - $q_0$, $q_1$ — the source and the target distribution of the transport problem.
> - $T$ — the optimal transport map between the two: the map that pushes $q_0$ to $q_1$ and minimises the squared distance it moves each point.
> - $C$ — the radius of the ball that both supports fit in: the bound on the norm of every point of either support.

## Remarks

- Both halves are regularity of the pair of distributions, so the condition is on the data. Bounded support keeps the transport problem from putting mass arbitrarily far apart; continuity of the map is what makes the interpolation of a coupled pair a homeomorphism rather than a map that folds, and so what makes the marginal vector field continuous.
- The source says the two are not directly verifiable, and gives a sufficient condition (A2'): a common compact convex support with Hölder densities bounded below. It is a condition on the data that no finite sample can check either.
- The source does not compare (A2) with the regularity theorems of optimal transport; it gives a sufficient condition for it, (A2'), by the Caffarelli regularity theorem as Villani (2008), Chapter 12, states it. The comparison with those theorems is this wiki's, and the wiki cites no note for Villani or Caffarelli, so it stays a remark and not a claim about the source.