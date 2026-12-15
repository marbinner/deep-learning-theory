---
type: result
summary: The flow that follows the expected velocity of the linear interpolation of a coupling carries the same law as the interpolation at every time, whatever the coupling.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2022rectified]]"
locator: "Theorem 3.3"
about: ["[[Flow matching]]", "[[Choice of coupling in flow matching]]"]
assumes: ["[[A rectifiable coupling]]"]
independent-of: [target, initialization, algorithm, regime]
models: []
architectures: []
review: draft
---

Let $x_0$ and $x_1$ be the endpoints of a coupling of the source distribution $\pi_0$ and the target distribution $\pi_1$, drawn jointly from it, and let $q_t = t x_1 + (1-t) x_0$ be its linear interpolation. Suppose the coupling is rectifiable, as in [[A rectifiable coupling]], so that the expected velocity $v_t$ of the interpolation is locally bounded and the flow

$$z_t = x_0 + \int_0^t v_{t'}(z_{t'})\,\mathrm{d}t'$$

exists and is unique. Then the law of $z_t$ equals the law of $q_t$ for every $t \in [0,1]$: in particular $z_1$ has the law of $x_1$, so the flow carries $\pi_0$ to $\pi_1$ whatever the coupling it started from, and the endpoints $(z_0, z_1)$ are again a coupling of the same two distributions.

```quote
Assume ${\boldsymbol{X}}$ is rectifiable and ${\boldsymbol{Z}}$ is its rectified flow.
Then $\mathrm{Law}(Z_{t})=\mathrm{Law}(X_{t})$ for $\forall t\in[0,1]$.
```

> [!notation]
> - $\pi_0$, $\pi_1$ — the source and the target distribution of the transport problem: what the flow starts from and what it ends at.
> - $q_t$ — the linear interpolation of the two endpoints at time $t$: $q_t = t x_1 + (1-t) x_0$.
> - $v_t(w)$ — the expected velocity of the interpolation: the mean of the velocity $\dot q_t$ given that the interpolation is at the point $w$ at time $t$.
> - $z_t$ — the rectified flow: the path that follows the expected velocity of the interpolation from the source point $x_0$.

## Proof

The source proves it in Section 3.1 by the continuity equation. For a smooth test function with compact support, the law of $q_t$ solves the continuity equation with the drift $v_t$ in the sense of distributions, because $v_t(q_t)$ is the mean of the velocity $\dot q_t$ given $q_t$; the flow $z$ is driven by the same field from the same starting point, so its law solves the same equation, and the two agree where the solution of the continuity equation is unique — the uniqueness that rectifiability assumes.

## Remarks

- Nothing in the statement restricts the coupling: the independent coupling, an optimal transport plan, or any other joint distribution of the two endpoints gives the same marginals along the flow. What the coupling decides is the field itself, and with it how straight the paths of the flow are and how much the field varies from one point to another.
- The result is about the population velocity field, the conditional mean of the endpoint direction. It says nothing about a network fitted to the regression objective from a finite sample, and so nothing about the error of the field that is actually simulated.
- The source uses it to justify treating the rectified coupling $(z_0, z_1)$ as data for the next round of rectification: it is a coupling of the same two distributions, so the procedure can be applied again.