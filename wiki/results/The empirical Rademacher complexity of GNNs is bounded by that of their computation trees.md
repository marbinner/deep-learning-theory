---
type: result
summary: For a sample of graphs, the empirical Rademacher complexity of a locally permutation-invariant GNN is at most the expected empirical Rademacher complexity of the sample's node-wise computation trees.
rigor: proved
kind: proposition
provenance: published
source: "[[garg2020generalization]]"
locator: "Proposition 6 (Section 5.1)"
assumes: ["[[Mean-field message-passing GNN]]", "[[Training set drawn independently from the data distribution]]", "[[Binary classification task]]"]
independent-of: [objective, initialization, algorithm, regime]
quantity: ["[[Rademacher complexity (definition)]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $\{G_1,\dots,G_n\}$ be a sample of $n$ graphs drawn independently from a distribution, and for each graph $G_j$ let $\tau_j$ be a depth-$L$ node-wise computation tree drawn from the distribution $q_j$ over the computation trees of the nodes of $G_j$. Let $\hat{\operatorname{Rad}}_n$ be the empirical Rademacher complexity of the GNN class on the graphs and on the sampled trees, respectively. Then

$$\hat{\operatorname{Rad}}_n(\mathcal{G})\le \mathbb{E}_{t_1,\dots,t_n}\hat{\operatorname{Rad}}_n(\mathcal{T}),$$

where $\mathcal{G}=\{G_1,\dots,G_n\}$ and $\mathcal{T}=\{\tau_1,\dots,\tau_n\}$. Equivalently, the complexity of the GNN on graphs is at most the expected complexity of classifying a single node-wise computation tree.

```quote
Let $\mathcal{G}=\{G_{1},\ldots,G_{m}\}$ be a set of i.i.d. graphs, and let $\mathcal{T}=\{t_{1},\ldots,t_{m}\}$ be such that $t_{j}\sim w^{\prime}(G_{j}),j\in[m]$. Denote by $\hat{\mathcal{R}}_{\mathcal{G}}$ and $\hat{\mathcal{R}}_{\mathcal{T}}$ the empirical Rademacher complexity of GNNs for graphs $\mathcal{G}$ and trees $\mathcal{T}$, respectively. Then $\hat{\mathcal{R}}_{\mathcal{G}}\leq\mathbb{E}_{t_{1},\ldots,t_{m}}\hat{\mathcal{R}}_{\mathcal{T}}.$
```

> [!notation]
> - $\mathcal{G}$ — the sample $\{G_1,\dots,G_n\}$ of $n$ graphs.
> - $G_j$ — the $j$-th graph of the sample.
> - $\mathcal{T}$ — the sample $\{\tau_1,\dots,\tau_n\}$ of computation trees.
> - $\tau_j$ — a depth-$L$ node-wise computation tree of graph $G_j$, drawn from $q_j$.
> - $q_j$ — the distribution over depth-$L$ node-wise computation trees induced by the nodes of $G_j$; the source writes it `$w^{\prime}(G_j)$`.
> - $\hat{\operatorname{Rad}}_n$ — the empirical [[Rademacher complexity (definition)|Rademacher complexity]] on $n$ examples.

## Proof

The source proves the proposition in its Appendix, immediately after the proof of Proposition 5, by writing the empirical Rademacher complexity of the GNN class on graphs as an expectation over the node-wise classifiers applied to the computation trees of the graphs, and then exchanging the expectation over the trees with the supremum over parameters using Jensen's inequality, since a supremum is convex. The resulting expectation over trees is the empirical Rademacher complexity of the tree class.

## Remarks

The source writes the sample size as `$m$`, which this wiki reserves for width; here it is $n$. The reduction works because the graph prediction is a sum of node-level predictions and each node-level prediction depends only on the depth-$L$ computation tree rooted at that node. It is the first step of the source's generalization analysis: the next step bounds the empirical Rademacher complexity of a single tree by [[The empirical Rademacher complexity of a GNN is bounded by its branching factor, depth, width and sample size]].
