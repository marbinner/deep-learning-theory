---
type: assumption
summary: The initial law is a probability density with well-defined entropy and second moment.
axis: initialization
source: "[[nitanda2022convex]]"
locator: "Section 2"
review: draft
---

The initial law $\rho_0$ is a probability density function with respect to Lebesgue measure on $\mathbb{R}^D$ whose entropy and second moment are well-defined.

> [!notation]
> - $\rho$ — the initial probability density of a particle, with subscript zero.
> - $D$ — the dimension of the parameter space of one particle.

```quote
Let $\mathcal{P}$ be the space of probability density functions with respect to $\mathrm{d}\theta$ on $\mathbb{R}^{d}$ such that the entropy and second moment are well-defined.
```

## Remarks

- The source writes the space of probability density functions as `\mathcal{P}` and the parameter dimension as `d`; here the initial law is $\rho_0$, the measure is Lebesgue measure, and the dimension is $D$. The source works with densities on this space throughout, so the initial law of the mean-field dynamics belongs to it.
- The condition makes the initial entropy and second moment finite; in the source's Theorem 1 the initial law is a member of this space.
