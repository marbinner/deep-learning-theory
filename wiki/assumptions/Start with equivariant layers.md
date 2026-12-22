---
type: assumption
summary: "Training starts from weights whose layers all commute with the action of a group, a point inside the set of equivariant layers of the architecture."
axis: initialization
source: "[[nordenfors2025optimization]]"
locator: "Appendix E; Section 4, where equivariant training comes first"
uses: ["[[Equivariant layers of an admissible architecture]]"]
review: draft
---

The initial weights lie in the set $\mathcal{A}_G$ of [[Equivariant layers of an admissible architecture|equivariant layers]] of the architecture: $\theta_0\in\mathcal{A}_G$. No further condition is put on them. Two ways to choose such a point are to draw it at random inside $\mathcal{A}_G$, and to train first with layers that are held in $\mathcal{A}_G$.

```quote
We now initialize each architecture on a random point in $\mathcal{E}$, and train each architecture in Nom, Aug and Equi mode from there
```

> [!notation]
> - $G$ — the group that acts on every layer.

## Remarks

- The usual random initialization does not meet the condition. It can have a distribution that the group does not change ([[Weights drawn from a group-invariant distribution]]), while each draw lies outside $\mathcal{A}_G$.
- A result under this condition is about staying in the set and not about reaching it.
