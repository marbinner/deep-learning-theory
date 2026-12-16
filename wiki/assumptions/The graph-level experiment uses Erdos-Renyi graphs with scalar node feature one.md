---
type: assumption
summary: The graph-level experiment trains and tests on Erdos-Renyi graphs with edge probabilities from 0.1 to 0.9, with every node carrying the scalar feature one.
axis: data
source: "[[ko2021learning]]"
locator: "Appendix B.1"
review: draft
---

The graph-level experiment generates Erdős–Rényi random graphs with edge probabilities ranging from $0.1$ to $0.9$, and every node of every graph carries the scalar feature $1$. It uses $5{,}000$ graphs for training, $1{,}000$ for validation and $2{,}500$ for test, and tests the extrapolation additionally on $2{,}500$ graphs of each structured type: ladder graphs, $4$-regular random graphs, random trees, expanders and Barabási–Albert graphs.

> [!notation]
> - $G$ — an input graph.
> - $v$ — a node of $G$.
> - $z_v$ — the scalar node feature, equal to one for every node.

```quote
For each task, we generated Erdős–Rényi (Erdős & Rényi, 1960) random graphs with probabilities ranging from $0.1$ to $0.9$. We trained and validated our model using such graphs with at least 20 and at most 30 nodes, and we tested on such graphs with at least 50 and at most 100 nodes, following the procedure in Xu et al. (2021).
We generated $5,000$ graphs for training, $1,000$ graphs for validation, and $2,500$ graphs for test. For all nodes, we used the scalar $1$ as the node feature.
```

## Remarks

- The condition is the data setup of the graph-level experiment of [[A GIN with generalized norm-based pooling extrapolates the harmonic task where basic pooling fails]]; the graph size ranges are a separate condition on the regime.
- The same node feature is used by the theorems of the source, where it is the condition [[Every node carries the scalar feature one]].
