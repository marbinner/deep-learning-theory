---
type: assumption
summary: "Two nodes of the graph are joined by exactly one path, of length equal to their graph distance."
axis: data
source: "[[barbero2024locality]]"
locator: "Proposition A.1 and Proposition 5.1"
review: draft
---

The graph contains two nodes $v$ and $u$ with $\operatorname{dist}_G(v,u)=r$ between which there is exactly one path, of length $r$.

```quote
Let $v,u\in\mathsf{V}$ with $d_{\mathsf{G}}(v,u)=r$, and assume that there exists a single path of length $r$ connecting $v$ and $u$.
```

> [!notation]
> - $G$ — a finite connected undirected graph.
> - $v$, $u$ — a node of the input graph.
> - $\operatorname{dist}_G$ — the shortest-path distance in $G$.
> - $r$ — the distance between $v$ and $u$ in $G$.

## Remarks

The condition is on the graph data: it restricts the graph to a pair of nodes joined by a single path, as assumed in Proposition A.1 of the source.
