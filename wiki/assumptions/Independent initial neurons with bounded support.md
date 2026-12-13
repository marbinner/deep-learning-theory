---
type: assumption
summary: The parameters of the hidden units of a two-layer network are drawn independently from one distribution with bounded support.
axis: initialization
source: "[[ferbach2024proving]]"
locator: "Assumption 1"
implies: ["[[Independent initial neurons]]"]
review: draft
---

At initialization, the parameters $(a_j, w_j)$ of the hidden units of a two-layer network, the output weight $a_j$ and the input weights $w_j$ of unit $j$, are independent draws from one distribution, and that distribution has a bounded support.

> [!notation]
> - $a_j$ — the output weight of hidden unit $j$ of a two-layer network.

```quote
The weights at initialization $\theta_{i}^{0}$ are i.i.d. with distribution $\rho_{0}$ which has bounded support.
```

## Remarks

The source writes the parameters of unit `i` as `θ_i = (a_i, w_i)` and the distribution as `ρ_0`. A Gaussian initialization does not have a bounded support; a uniform one does.
