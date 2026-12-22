---
type: assumption
summary: "The action of a group on the weights of a network maps every choice of weights that the architecture allows to another choice that it allows."
axis: architecture
source: "[[nordenfors2024ensembles]]"
locator: "Definition 5"
uses: ["[[Equivariant layers of an admissible architecture]]"]
implies: ["[[Admissible layers compatible with the equivariant layers]]"]
review: draft
---

In the setting of [[Equivariant layers of an admissible architecture]], the space $\mathcal{A}$ of admissible weights is closed under the action of the group $G$: if $\theta\in\mathcal{A}$, then $g\cdot\theta\in\mathcal{A}$ for every $g\in G$.

```quote
It turned out that the sets $\mathcal{L}\cap\mathcal{H}_{G}$ are invariant under augmented training dynamics under some additional geometric assumptions on $\mathcal{L}$. [...] The space $\mathcal{L}$ is $\rho$-invariant if $\rho(g)\mathcal{L}\subseteq\mathcal{L}$ for all $g\in G$.
```

> [!notation]
> - $G$ — the group that acts on every layer.
> - $g$ — an element of $G$.

## Remarks

- Fully connected layers meet the condition for every group, since all matrices are allowed. Convolutions meet it for quarter turns if the support of the filters is unchanged by quarter turns.
- It implies [[Admissible layers compatible with the equivariant layers]] when the group preserves the inner product of every layer ([[nordenfors2025optimization]], Proposition 3.4). It is not implied by it.
- Neither condition says that the weights are equivariant. They say that the architecture has no built-in preference against the group.
