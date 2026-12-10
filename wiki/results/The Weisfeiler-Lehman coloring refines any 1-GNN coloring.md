---
type: result
summary: For any labeled graph, every iteration of the 1-WL coloring refines the coloring induced by any 1-GNN, for any initial encoding consistent with the labels and any weights.
rigor: proved
kind: theorem
provenance: published
source: "[[morris2019weisfeiler]]"
locator: "Theorem 1"
assumes: ["[[Message-passing GNN]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $(G, l)$ be a labeled graph and let $\omega^{(l)}$ be the coloring induced on its nodes by a 1-dimensional GNN of the message-passing form, for any initial encoding $\omega^{(0)}$ consistent with $l$ and any weights. Then for every iteration $t \ge 0$ the $t$-th coloring $\kappa_l^{(t)}$ of the [[Weisfeiler-Leman test]] refines $\omega^{(t)}$: whenever two nodes share a WL color they share the GNN's feature vector. So the GNN never separates two nodes the test colors alike, on any graph, at any depth, with any parameters.

> [!notation]
> - $\kappa_l^{(t)}$ — the color of node $v$ after $t$ iterations of the test, written as a coloring of all nodes. The source writes the color of a node without its index and the iteration as a superscript.
> - $\omega^{(t)}$ — the coloring of the nodes by the GNN features after $t$ layers.

```quote
Let $(G,l)$ be a labeled graph. Then for all $t\geq 0$ and for all choices of initial colorings $f^{(0)}$ consistent with $l$, and weights $\mathbf{W}^{(t)}$, $c^{(t)}_{l}\sqsubseteq f^{(t)}\,.$
```

## Proof

The source proves it in its Appendix (Theorem 5 there), by induction on $t$. The initial encoding is consistent with $l$, so equal WL colors at $t = 0$ imply equal features. If equal WL colors at $t$ force equal features at $t$, then equal WL colors at $t+1$ mean the node's own color and the multiset of its neighbors' colors coincide at $t$; by the induction hypothesis the feature and the multiset of neighbor features coincide at $t$, and the aggregation and merge functions, applied to identical inputs, give equal features at $t+1$.

## Remarks

The theorem covers the broad message-passing class of the source, in which the aggregation and merge are any differentiable permutation-invariant functions (its Eq. (6)), and holds for every choice of weights — it is a statement about the architecture, not about trained parameters. It is the same upper bound as [[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]] from the other direction: there the GNN separating two graphs implies the test does; here the test's coloring is refined by the GNN's at every node. The source notes that the power of 1-WL is completely characterized, so the characterization transfers to 1-GNNs, and that both share 1-WL's shortcomings, such as failing to count triangles.
