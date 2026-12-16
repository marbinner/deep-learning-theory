---
type: assumption
summary: The risk of the mean-field network, as a functional of the density of its parameters, has a smooth functional derivative that grows at most quadratically and is convex in the density.
axis: objective
source: "[[nitanda2022convex]]"
locator: "Assumption 1"
review: draft
---

For the convex functional $F$ of the density $q$ that the [[Mean-field Langevin dynamics (definition)|mean-field Langevin dynamics]] minimizes, the functional derivative $\delta F/\delta q$ exists and is smooth in the parameter, the functional derivative grows at most quadratically in the parameter, uniformly over densities, and $F$ is convex in the density; the normalization constant $Z(q)$ of the [[Proximal Gibbs distribution (definition)|proximal Gibbs distribution]], built from this derivative, is finite.

```quote
#### Assumption 1 .

For a functional $F:\mathcal{P}\to\mathbb{R}$ and any $q\in\mathcal{P}$, assume the functional derivative $\frac{\delta F}{\delta q}(q)(\theta)$ exists and is smooth in $\theta$. Moreover, assume $|Z(q)|<\infty$, $\frac{\delta F}{\delta q}(q)(\theta)=O(1+\|\theta\|_{2}^{2})$ uniformly over $\mathcal{P}$, and $F$ is a convex functional, that is, (3) holds for any $q,q^{\prime}\in\mathcal{P}$.
```

## Remarks

- Convexity of $F$ is what makes the entropy-regularized objective $F(q) + \lambda\,\mathbb{E}_q[\log q]$ convex in $q$, so that a stationary point is a global minimum. The growth bound and the finiteness of $Z$ are conditions the source states with the assumption and uses in the analysis; what each of them "keeps" is not something the source says.
- The source verifies the assumption for the mean-field networks it introduces, two-layer networks with smooth bounded neurons, a smooth convex loss and an $\ell_2$ penalty ([[nitanda2022convex]], Section 2.3, "Verification of assumptions").