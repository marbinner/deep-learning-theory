---
type: result
summary: With the coupling of the endpoints given by an optimal transport plan and the conditional noise vanishing, the marginal path of conditional flow matching solves the dynamic optimal transport problem between the two distributions.
rigor: proved
kind: proposition
provenance: published
source: "[[tong2023improving]]"
locator: "Proposition 3.4"
about: ["[[Flow matching]]"]
assumes: ["[[OT coupling of the endpoints]]"]
independent-of: [target, initialization, algorithm, regime]
review: draft
---

Let $q_0$ and $q_1$ be the source and the target distribution. In conditional flow matching, the conditioning variable $z$ is a pair of a source point $x_0$ and a target point $x_1$, the conditional path is the Gaussian

$$p_t(x \mid z) = \mathcal{N}\big(x \mid t x_1 + (1-t) x_0, \sigma^2\big)$$

with the conditional vector field $u_t(x \mid z) = x_1 - x_0$, and the marginal path and vector field are the mixture over the coupling $q(z)$, as in [[The marginal vector field generates the marginal probability path]]. Take the coupling to be an optimal transport plan $\pi$ between $q_0$ and $q_1$, so that $z$ is drawn jointly from $\pi$ rather than independently from the two marginals. Suppose the regularity properties of $q_0$, $q_1$ and $\pi$ that the source assumes. Then the results of the independent coupling hold for this coupling, and as $\sigma^2 \to 0$ the marginal path $p_t$ and field $u_t$ minimize the dynamic optimal transport cost

$$\inf_{p_t, u_t} \int_{\mathbb{R}^d} \int_0^1 p_t(x) \lVert u_t(x) \rVert^2 \, \mathrm{d}t \, \mathrm{d}x$$

over paths with the boundary conditions $p_0 = q_0$ and $p_1 = q_1$ and the continuity equation: $u_t$ solves the dynamic optimal transport problem between $q_0$ and $q_1$.

```quote
The results of 3.3 also hold for $q(z)$ in (17). Furthermore, assuming regularity properties of $q_{0}$, $q_{1}$, and the optimal transport plan $\pi$, as $\sigma^{2}\to 0$ the marginal path $p_{t}$ and field $u_{t}$ minimize (7), i.e., $u_{t}$ solves the dynamic optimal transport problem between $q_{0}$ and $q_{1}$.
```

> [!notation]
> - $q_0$ — the source distribution: the distribution of the point the flow starts from.
> - $q_1$ — the target distribution: the distribution of the data sample the flow ends at.

## Proof

The source states Proposition 3.4 and says its proof is in Appendix A, but the published paper's Appendix A is an empty heading and every proof reference in the text reads "See proof on page ." (Appendix A at the page the source's own references point to is empty in the published version and in the arXiv rendering). What the text does say is that Proposition 3.3 gives the boundary conditions of the marginal path for the independent coupling, that the results of 3.3 also hold for the optimal transport coupling of Eq. (17), and that under regularity assumptions on $q_0$, $q_1$ and the plan the marginal path and field minimize the dynamic optimal transport cost as $\sigma^2 \to 0$; the derivation the proof would contain is not in the text.

## Remarks

- The statement is a limit: for a fixed positive $\sigma$ the marginal path is the one of the smoothed endpoints (Proposition 3.3 of the source), not the dynamic optimal transport path; the minimization is as the noise vanishes.
- The regularity properties of the endpoints and of the plan are assumed, not proved; the source cites Benamou and Brenier (2000) for the equivalence of the dynamic and static formulations under compact support and a bounded density.
- The conditional path is an optimal transport path between its own endpoints for every coupling, but the marginal path is not in general an optimal transport path between $q_0$ and $q_1$; it is only in this limit that the marginal path solves the dynamic problem.