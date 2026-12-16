---
type: result
summary: For the regularized empirical risk of a mean-field network, the duality gap between a density and its dual variable is the entropy weight times the KL divergence to its proximal Gibbs distribution, closing exponentially along the dynamics.
rigor: proved
kind: theorem
provenance: published
source: "[[nitanda2022convex]]"
locator: "Theorem 3 and Corollary 3"
assumes: ["[[The functional is convex]]", "[[The proximal Gibbs distributions satisfy a log-Sobolev inequality]]", "[[Mean-field Langevin dynamics (definition)]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Mean-field Langevin dynamics]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Let the regularized empirical risk of a mean-field network be minimized over densities, with convex differentiable loss $\ell$ and entropy weight $\lambda$, and let each density $q$ carry the dual variable $g_q$ made of the loss derivatives at its network outputs. Then the duality gap between $q$ and $g_q$ is exactly

$$\mathrm{R}(q) - \mathrm{D}(g_q) = \lambda\,\operatorname{KL}(q\,\lVert\,s_q) \ge 0,$$

where $\mathrm{R}$ is the regularized empirical risk and $\mathrm{D}$ the dual objective: the gap equals $\lambda$ times the KL divergence from $q$ to its [[Proximal Gibbs distribution (definition)|proximal Gibbs distribution]] $s_q$, and it is never negative. When the regularized empirical risk is minimized by the [[Mean-field Langevin dynamics (definition)|mean-field Langevin dynamics]], the gap along the trajectory is bounded by

$$\inf_{s \in [0,t]} \bigl(\mathrm{R}(q_s) - \mathrm{D}(g_{g_s})\bigr) \le \frac{\exp(-2\alpha\lambda(t-1))}{2\alpha\lambda}\,\bigl(\mathrm{R}(q_0) - \mathrm{R}(q_\star)\bigr)$$

for $t \ge 1$, with $\alpha$ the log-Sobolev constant of [[The proximal Gibbs distributions satisfy a log-Sobolev inequality]]: the dynamics closes the duality gap exponentially, and with it solves the dual problem as well, the dual objective at $g_{q_t}$ converging to the dual optimum. The bound is under the settings Corollary 3 invokes: the same settings as in the source's Corollary 1 and Theorem 3, that is, [[The functional is convex]] and [[The proximal Gibbs distributions satisfy a log-Sobolev inequality]].

> [!notation]
> - $\mathrm{R}$ — the regularized empirical risk of the mean-field network as a functional of the density; the source writes it `\mathcal{L}`.
> - $\mathrm{D}$ — the dual objective of the empirical risk minimization problem, over the vectors of loss derivatives; the source writes it `\mathcal{D}`.
> - $g$ — a vector of one dual variable per training sample, the loss derivatives at the network outputs of the density.
> - $s_q$ — the proximal Gibbs distribution of the density $q$: a function of the density and of the parameter, built from the functional derivative of the risk at $q$.

```quote
#### Theorem 3 (Duality Theorem) .

Suppose $\ell(\cdot,y)$ is convex and differentiable.
For any $q\in\mathcal{P}$ the duality gap between $q\in\mathcal{P}$ and $g_{q}$ of the problems (24) and (25) is

$$0\leq\mathcal{L}(q)-\mathcal{D}(g_{q})=\lambda\mathrm{KL}(q\|p_{q}).$$

[...]

#### Corollary 3 .

Consider the evolution $\{q_{t}\}_{t\geq 0}$ ,which satisfies (8) for the problem (24) under the same settings as in Corollary 1 and Theorem 3.
Let $\{g_{q_{t}}\}_{t\geq 0}$ be the associated dynamics in $\mathbb{R}^{n}$. Then for $t\geq 1$,

$\displaystyle\inf_{s\in[0,t]}$
$\displaystyle\{\mathcal{L}(q_{s})-\mathcal{D}(g_{g_{s}})\}$

$\displaystyle\leq\frac{\exp(-2\alpha\lambda(t-1))}{2\alpha\lambda}\left(\mathcal{L}(q_{0})-\mathcal{L}(q_{*})\right).$$
```

## Proof

The source states Theorem 3 in Section 4.1 and proves it in Appendix A.4: the Fenchel conjugate of the loss, the identity $q_{g_q}\propto p_q$ and direct computation give $\mathrm{D}(g_q)=\mathrm{R}(q)-\lambda\,\operatorname{KL}(q\,\lVert\,s_q)$ for every $q$; at the optimum $g_{q_\star}$ solves the dual problem, the source's observation after Theorem 3. Corollary 3 combines this identity with [[The mean-field Langevin dynamics decreases the entropy-regularized objective at an exponential rate]] and its Corollary 1, which bounds the KL divergence to the proximal Gibbs distribution along the dynamics.

## Remarks

- The identity is exact, not a bound: at every density the duality gap is the entropy weight times the distance to its proximal Gibbs distribution, so the gap measures how far the density is from being a fixed point of the dynamics, and it can be computed without knowing the optimum, which the source demonstrates numerically on a regression problem.
- The convergence statement needs the settings of Corollary 1 of the source: the mean-field network with a smooth loss with bounded derivative, bounded neurons and a quadratic regularizer, for which [[The proximal Gibbs distributions satisfy a log-Sobolev inequality]] holds ([[nitanda2022convex]], Appendix A.1); the identity itself needs only convexity and differentiability of the loss.
- The dual variable $g_q$ lives in $\mathbb{R}^n$, one entry per training sample, so the dual problem the dynamics solves has as many variables as the training set; the source reads this as the mean-field dynamics solving a min-max problem over the network and the dual variables at once.