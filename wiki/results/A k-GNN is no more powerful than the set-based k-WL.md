---
type: result
summary: For every order k ≥ 2, the coloring of the set-based k-WL refines the coloring induced by any k-GNN, for any consistent initial features and any weights.
rigor: proved
kind: proposition
provenance: published
source: "[[morris2019weisfeiler]]"
locator: "Proposition 3"
assumes: ["[[Message-passing GNN]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $(G, l)$ be a labeled graph and $k \ge 2$. Let $\varrho_k^{(t)}$ be the coloring of the $k$-element node sets by a $k$-dimensional GNN ($k$-GNN) that passes messages between the $k$-sets sharing $k-1$ elements, for any initial coloring $\varrho_k^{(0)}$ consistent with $l$ and any weights. Then for every $t \ge 0$ the $t$-th coloring $\vartheta_{\mathrm{s},k}^{(t)}$ of the set-based $k$-WL refines $\varrho_k^{(t)}$. As at order $1$, the higher-order test bounds what the higher-order network can distinguish.

> [!notation]
> - $\vartheta_{\mathrm{s},k}^{(t)}$ — the color of a $k$-element node set after $t$ iterations of the set-based $k$-WL, written as a coloring of all $k$-sets.
> - $\varrho_k^{(t)}$ — the coloring of the $k$-element node sets by the $k$-GNN features after $t$ layers.

```quote
Let $(G,l)$ be a labeled graph and let $k\geq 2$. Then for all $t\geq 0$, for all choices of initial colorings $f_{k}^{(0)}$ consistent with $l$ and for all weights $\mathbf{W}^{(t)}$, $c^{(t)}_{\text{s},k,l}\sqsubseteq f^{(t)}_{k}\,.$
```

## Proof

The source proves it in its Appendix (Proposition 17 there) by the same induction as for order $1$: equal set-based $k$-WL colors at $t$ mean the $k$-sets have the same atomic type and the same multisets of neighbor colors, so by the induction hypothesis their $k$-GNN features coincide at $t$, and the layer functions, applied to identical inputs, give equal features at $t+1$.

## Remarks

The $k$-GNN of the source runs on $k$-element subsets of the nodes, with a local neighborhood (sets sharing an edge with the given set) and a global neighborhood (the rest), and the bound is for the set-based variant of $k$-WL, which the source notes differs slightly from the folklore variant of $k$-WL. The result lifts the order-1 upper bound to every order: no $k$-GNN distinguishes $k$-sets better than the test it is built from.
