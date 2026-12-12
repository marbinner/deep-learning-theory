---
type: assumption
summary: The output weights and the hidden weights scaled by the square root of the dimension come from distributions that do not depend on the dimension, the output weight is bounded and the hidden weight symmetric and sub-Gaussian.
axis: initialization
source: "[[abbe2022merged]]"
locator: "A2"
review: draft
---

The initialization of a [[Two-layer network (definition)|two-layer network]] does not depend on the input dimension. The output weight $a$ and the hidden weight $w$ scaled by $\sqrt d$ of one unit are drawn from distributions $\nu_a$ and $\nu_w$ that are independent of $d$, the output weight is bounded on its support, and $\nu_w$ is symmetric and sub-Gaussian.

```quote
(Initialization) The initialization verifies $(a_{i}^{0},\sqrt{d}\cdot{\bm{w}}_{i}^{0})\sim\mu_{a}\otimes\mu_{w}^{\otimes d}$ where the distributions $\mu_{a},\mu_{w}\in{\mathcal{P}}(\mathbb{R})$ are independent of $d$ with $|a|\leq K$ on the support of $\mu_{a}$ and $\mu_{w}$ is symmetric and $K^{2}$-sub-Gaussian.
```

> [!notation]
> - $\nu$ — a distribution on the parameter of a unit at initialization: $\nu_a$ is that of the output weight and $\nu_w$ that of each coordinate of the hidden weight scaled by $\sqrt d$.

## Remarks

- The scaling is the one that keeps the hidden pre-activations of order one as $d$ grows: each coordinate of $w$ is of order $1/\sqrt d$, so $w^\top x$ has the scale of its projection on the relevant coordinates.
- In the dimension-free limit the first-layer weights start at zero, because the coordinates of the hidden weight are of order $1/\sqrt d$ and so vanish as $d\to\infty$. This is the initialization at which the limit dynamics of the source starts, and the reason its first-layer weights have to travel before any monomial is learned.
- The source bounds the output weight and the response by a common constant `K`; this note says "bounded" without naming the constant, because $K$ is a kernel in this wiki.
- The source writes the output weight as `a` and the hidden weight as `w`; this note keeps them, and writes the symbol $\nu_a$ and $\nu_w$ for their distributions.