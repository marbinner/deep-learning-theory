---
type: result
summary: For every order k ≥ 2 and every iteration there are weights and a k-GNN architecture whose coloring of k-sets is equivalent to the set-based k-WL coloring.
rigor: proved
kind: proposition
provenance: published
source: "[[morris2019weisfeiler]]"
locator: "Proposition 4"
assumes: ["[[Message-passing GNN]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $(G, l)$ be a labeled graph and $k \ge 2$. Then for every $t \ge 0$ there exists a sequence of weights and a $k$-GNN architecture whose coloring $\varrho_k^{(t)}$ of the $k$-element node sets is equivalent to the $t$-th coloring $\vartheta_{\mathrm{s},k}^{(t)}$ of the set-based $k$-WL. With [[A k-GNN is no more powerful than the set-based k-WL]], this says that for suitable weights a $k$-GNN distinguishes $k$-sets with exactly the power of the set-based $k$-WL at its order.

> [!notation]
> - $\vartheta_{\mathrm{s},k}^{(t)}$ — the color of a $k$-element node set after $t$ iterations of the set-based $k$-WL, written as a coloring of all $k$-sets.
> - $\varrho_k^{(t)}$ — the coloring of the $k$-element node sets by the $k$-GNN features after $t$ layers.

```quote
Let $(G,l)$ be a labeled graph and let $k\geq 2$. Then for all $t\geq 0$ there exists a sequence of weights $\mathbf{W}^{(t)},$ and a $k$-GNN architecture such that $c^{(t)}_{\text{s},k,l}\equiv f^{(t)}_{k}\,.$
```

## Proof

The source proves it in its Appendix (Proposition 18 there) by the same construction as at order $1$: an equivalent WL update rule, a matrix form of the $k$-GNN layer, and weights that make the sign matrix non-singular, with the sign activation simulable by ReLU operations.

## Remarks

As at order $1$, the weights exist but are not given as a training recipe, and the statement is about distinguishability, not generalization. The source's hierarchical variant, which initializes the $k$-GNN features from a $(k-1)$-GNN, satisfies both propositions, so its representational capacity is the same as a standard $k$-GNN's; hierarchy is offered as an inductive bias, not as extra power.
