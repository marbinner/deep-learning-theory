---
type: assumption
summary: Each sampled computation tree has branching factor at most a fixed number, rather than the whole input graph having bounded maximum degree.
axis: data
source: "[[garg2020generalization]]"
locator: "Section 5.2"
review: draft
---

Each sampled node-wise computation tree $\tau_j$ in the training sample has branching factor at most $\Delta$: the maximum number of neighbors of any node of the tree is at most $\Delta$. This is a condition on the sampled trees, not on the maximum degree of the entire input graph; a bounded-degree whole graph is stronger than what the source assumes.

```quote
We now bound $\hat{\mathcal{R}}_{\mathcal{T}}(\mathcal{J}_{\gamma})$, when each tree $t_{j}\in\mathcal{T}$ has a branching factor (i.e., maximum number of neighbors for any node) at most $d$, and $\mathcal{J}_{\gamma}$ maps each $(t,y)$ pair to $\mathrm{loss}_{\gamma}(-p(f_{c}(t;\Theta),y))$.
```

> [!notation]
> - $\Delta$ — the branching factor bound for each sampled computation tree; the source writes it `$d$`.
> - $\tau_j$ — the $j$-th computation tree in the sample; the source writes it `$t_j$`.

## Remarks

The bound of the source's Proposition 7 is stated for computation trees whose branching factor is at most the source's `$d$`. It does not require a uniform bound on the degree of the whole input graph: for a GNN of depth $L$, a node's computation tree only records the nodes and edges in its $L$-hop neighborhood, so a tree can have branching factor at most $\Delta$ even when the graph elsewhere has higher-degree nodes. Bounding the whole graph's maximum degree by $\Delta$ is sufficient for the tree condition but stronger than the source's assumption.
