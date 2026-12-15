---
type: assumption
summary: The domains of the minimization and maximization are compact and convex, and the coupling function is continuous and convex-concave.
axis: objective
source: "[[thrampoulidis2014gaussian]]"
locator: "Theorem II.1(ii)"
review: draft
---

In the [[Primary and auxiliary optimization problems|primary and auxiliary optimizations]], the domains $\mathcal{S}_u \subset \mathbb{R}^{p}$ and $\mathcal{S}_v \subset \mathbb{R}^{n}$ are compact and convex, and the coupling function $\psi$ is continuous on $\mathcal{S}_u \times \mathcal{S}_v$ and convex-concave: convex in $u$ for every fixed $v$ and concave in $v$ for every fixed $u$.

```quote
If ${\mathcal{S}}_{\mathbf{x}}^{(n)}$, ${\mathcal{S}}_{\mathbf{y}}^{(n)}$ are convex and $\psi^{(n)}(\cdot,\cdot)$ is convex-concave on ${\mathcal{S}}_{\mathbf{x}}^{(n)}\times{\mathcal{S}}_{\mathbf{y}}^{(n)}$, then, for any $n\in\mathbb{N}$, $\mu\in\mathbb{R}$ and $t>0$: $\displaystyle{\mathbb{P}}\left(|{\Phi}^{(n)}(\mathbf{G})-\mu|>t\right)\leq 2{\mathbb{P}}\left(|{\phi}^{(n)}(\mathbf{g},\mathbf{h})-\mu|\geq t\right).$
```

## Remarks

- Compactness and continuity are already part of a [[Primary and auxiliary optimization problems|GMT-admissible sequence]]; this condition adds convexity of the two domains and convex-concavity of $\psi$.
- The source's statement (i), the one-sided lower-tail bound, does not need this condition. It is this condition that yields the two-sided tail comparison and, together with the auxiliary convergence and quadratic growth conditions, the limit of the primary minimizer's norm in Theorem II.1(iii).
