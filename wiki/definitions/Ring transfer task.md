---
type: definition
kind: object
summary: "A graph-transfer task in which a single source node must pass its label to a single target node at graph distance r, the graph being a ring of two paths of length r or any graph with the same distance."
source: "[[mishayev2025short]]"
locator: "Section 2"
review: draft
---

The **Ring transfer task** is the graph-transfer task of a single source node $s$ and a single target node $z$ on a graph whose node set is split into the two nodes and the nodes that conduct information between them: on the ring, the two are joined by two disjoint paths of length $r$, the radius of the task, and the goal is to give the target node the label of the source. Every node feature is a pair of an identifier, one for the source and zero for the others, and a label. The task was introduced by Bodnar et al. and further studied by [[digiovanni2023oversquashing]], whose graph-transfer tasks place a source and a target at distance $r$ and ask the network to carry the feature of one to the other across the three topologies CrossedRing, Ring and CliquePath; the source states its result for any graph in which the two nodes are at distance $r$, the ring being the example.

> [!notation]
> - $G$ — a finite undirected connected graph with node set $V$ and edge set $E$.
> - $V$, $E$ — the node set and edge set of $G$.
> - $s$, $z$ — the source node and the target node of the task; the source writes the target as `t`.
> - $r$ — the graph distance between two nodes of $G$.

```quote
The second problem, Ring Transfer, is a simple graph-transfer task introduced by Bodnar et al. [21] and further studied by Di Giovanni et al. [9]. Here, a source node $s$ and a target node $t$ are connected by two paths of length $r$ (see fig. 1(b)). The goal is to transfer the label $\ell_{s}$ from the source to the target.
```

## Remarks

The source writes the identifier and the label of a node as `iota_v` and `ell_v`; this note describes them in words. The task separates the two mechanisms the source calls the bottleneck effect and the vanishing gradient: [[A ring transfer task needs r iterations but a feature dimension independent of r]] shows it needs depth but no feature dimension that grows with the radius, while its Two-Radius problem shows the bottleneck at radius two.