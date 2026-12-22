---
type: assumption
summary: "The two units start in a fixed compact set in which their output weights are positive and their weight vectors lie on opposite sides of the direction of the source task."
axis: initialization
source: "[[zhao2026rare]]"
locator: "Section 3 and Appendix 18"
review: draft
---

The initial parameters lie in a compact set $\mathcal{K}$ of the following region. Both output weights are positive. The weight vectors $w_1$ and $w_2$ lie on opposite sides of the direction of the source task, at an angle of less than $\pi$ to each other. The products $\omega_j = V_j \lVert w_j \rVert$ satisfy $0 < \omega_j < 1$ and $\omega_1 + \omega_2 < 3/4$.

```quote
Let $\mathcal{D}$ be the set of parameters in which both neurons have positive heads and lie on opposite sides of the source direction, [...] constructs a compact $K\subset\mathcal{D}_{0}$ with explicit positive parameter and angular margins and proves
```

> [!notation]
> - $\mathcal{K}$ — the compact set of initial parameters.
> - $V_j$ — the second-layer weight of unit $j$.
> - $\omega_j$ — the size of unit $j$: its output weight times the norm of its weight vector.

## Remarks

Under independent standard Gaussian weights the set has a probability of a little more than $0.0106$, and the whole region has about $0.0108$. Every start in the set has a target risk above $0.59$.
