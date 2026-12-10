---
type: result
summary: For every iteration there are weights and a 1-GNN architecture whose node coloring is equivalent to the 1-WL coloring, so the two distinguish (sub-)graphs with exactly the same power.
rigor: proved
kind: theorem
provenance: published
source: "[[morris2019weisfeiler]]"
locator: "Theorem 2"
assumes: ["[[Message-passing GNN]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $(G, l)$ be a labeled graph. Then for every $t \ge 0$ there exists a sequence of weights and a 1-dimensional GNN architecture whose node coloring $\omega^{(t)}$ is equivalent to the $t$-th [[Weisfeiler-Leman test]] coloring $\kappa_l^{(t)}$: the two colorings refine each other, so they partition the nodes identically. With [[The Weisfeiler-Lehman coloring refines any 1-GNN coloring]], this says that for suitable weights a 1-GNN distinguishes non-isomorphic (sub-)graphs with exactly the power of the 1-WL test.

> [!notation]
> - $\omega^{(t)}$ — the coloring of the nodes by the GNN features after $t$ layers.

```quote
Let $(G,l)$ be a labeled graph. Then for all $t\geq 0$ there exists a sequence of weights $\mathbf{W}^{(t)},$ and a $1$-GNN architecture such that $c^{(t)}_{l}\equiv f^{(t)}\,.$
```

## Proof

The source proves it in its Appendix (Theorem 6 there), first for graphs whose nodes all start with one color and then for colored graphs. It replaces the WL update by an equivalent rule that hashes only the multiset of neighbor colors, shows the two rules give equivalent colorings, and writes a GNN layer in matrix form with the sign activation and bias $-1$. A lemma on integer matrices with distinct rows gives weights that make the sign matrix non-singular, so the GNN features separate exactly the nodes the WL test separates; an appendix corollary shows the sign function can be simulated with ReLU operations, so the choice of activation is not a real restriction.

## Remarks

The weights are existentially quantified: the theorem says a suitable initialization exists, not that training finds it, and the source presents 1-GNNs as "an extension of the 1-WL which in principle have the same power but are more flexible in their ability to adapt to the learning task at hand and are able to handle continuous node features". The encoding of the labels matters: the source notes the result holds for the simple architecture (its Eq. (5)) "provided we choose the encoding of the initial labeling in such a way that different labels are encoded by linearly independent vectors". The statement is about distinguishability of nodes and (sub-)graphs, not about generalization.
