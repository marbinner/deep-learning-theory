---
type: assumption
summary: Each hidden unit starts with a random unit direction and a random output sign, both multiplied by one scale that goes to zero.
axis: initialization
source: "[[town2026mildly]]"
locator: "Assumption 3, Section 2"
implies: ["[[Initialization at a vanishing scale]]"]
review: draft
---

The first-layer weights and the output weight of unit $j$ of a two-layer network start at
$$w_j(0) = \alpha u_j, \qquad V_j(0) = \alpha s_j ,$$
where the directions $u_j$ are independent and uniform on the unit sphere $\mathbb{S}^{d-1}$, the signs $s_j$ are independent and uniform on $\{-1, 1\}$, and the scale $\alpha > 0$ goes to zero. The two layers of a unit start with the same norm, $|V_j(0)| = \lVert w_j(0) \rVert$.

```quote
For all $j\in[m]$ we have $a_{j}(0)=\alpha\,s_{j}$ and $w_{j}(0)=\alpha\,u_{j}$, where $s_{j}\stackrel{{\scriptstyle\text{{iid}}}}{{\sim}}\mathcal{U}(\{\pm 1\})$ and $u_{j}\stackrel{{\scriptstyle\text{{iid}}}}{{\sim}}\mathcal{U}(\mathbb{S}^{d-1})$. [...] Whilst the assumption of strictly balanced initialization is partly to simplify the analysis,
```

> [!notation]
> - $V_j$ — the output weight of unit $j$.
> - $\alpha$ — the scale of the initialization.
> - $u_j$ — the initial direction of unit $j$, a unit vector.
> - $s_j$ — the sign of the output weight of unit $j$ at initialization.

## Remarks

Under gradient flow on a network of positively homogeneous units the two norms of a unit stay equal and the sign of its output weight does not change (the source's Proposition 1, which it takes from earlier work).
