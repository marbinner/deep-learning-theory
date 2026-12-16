---
type: assumption
summary: Every node of every graph carries the same scalar input feature, namely one.
axis: data
source: "[[ko2021learning]]"
locator: "Theorem 1, Appendix B.1 and Appendix B.2"
review: draft
---

Every node $v$ of every input graph $G$ carries the scalar input feature $z_v=1$; no other node feature is given. The graph-level experiments of the source use the same scalar feature $1$ for all nodes (Appendix B.1); the node-level experiments use different node features (Appendix B.2).

> [!notation]
> - $G$ — the input graph.
> - $v$ — a node of $G$.
> - $z_v$ — the input feature of node $v$, a scalar equal to one.

```quote
Assume all the nodes in $G$ have the same scalar feature $1$. Then, a GNN defined as equation 5 trained with squared loss in the NTK regime learns the harmonic task function (equation 7).
```

## Remarks

- The source states this condition in both Theorem 1 and Theorem 2; it is what makes the sum over neighbors at each node equal its degree.
- The graph sizes and distribution are not part of this condition: the theorems take arbitrary graphs whose nodes all carry the feature one, and the graph-level experiments separately use Erdős–Rényi graphs of bounded sizes.
