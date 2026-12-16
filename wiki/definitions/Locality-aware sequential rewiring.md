---
type: definition
kind: procedure
summary: A graph-rewiring procedure that adds edges to nodes at increasing graph distance in snapshots, prioritizing pairs with few walks between them.
axis: architecture
source: "[[barbero2024locality]]"
locator: "Section 4 and Section 5, Eqs. (5), (8) and (9)"
review: draft
---

**Locality-aware sequential rewiring** (LASER) is the instantiation, in the source, of a sequential graph-rewiring paradigm on a finite connected undirected graph $G$, with $T$ snapshots $G_0=G, G_1, \dots, G_T$ on the same nodes: at snapshot $s$, for each node $v$, one adds an edge from $v$ to the fraction $\rho$ of the nodes at distance exactly $s+1$ from $v$ in the input graph $G$ that have the lowest connectivity score

$$\mu_k(v,u)=(\tilde A^k)_{vu}, \qquad \tilde A := A + I,$$

where $A$ is the adjacency matrix of $G$, $I$ is the identity matrix, $\rho \in (0,1]$ is a density parameter, and a fraction smaller than one is rounded to one. Edges added at snapshot $s$ have relation type $s$, so a message-passing layer aggregates separately over the input graph and over the edges newly added at each snapshot.

> [!notation]
> - $T$ — the number of snapshots of the rewiring; the source writes it $L$.
> - $s$ — the index of a snapshot, from $1$ to $T$.
> - $\rho$ — the fraction of the nodes at distance $s+1$ to which each node is joined at a snapshot.
> - $\mu_k$ — the connectivity score, the number of walks of length at most $k$ between two nodes.
> - $A$ — the adjacency matrix of $G$.
> - $\tilde A$ — the adjacency matrix of $G$ with a self-loop at every node, $A+I$.
> - $G$ — a finite connected undirected graph with node set and neighbor sets $N_G(v)$.
> - $v$, $u$ — a node of the input graph.
> - $N_G(v)$ — the set of nodes adjacent to $v$. The source writes the neighbor set with the calligraphic `N`; this wiki reserves that symbol for the normal distribution.

```quote
Because of that, we propose a more efficient connectivity measure: $$\mu_{k}(v,u):=(\tilde{\mathbf{A}}^{k})_{vu},\quad\tilde{\mathbf{A}}:=\mathbf{A}+\mathbf{I}.$$ [...] Given a node $v$ and a snapshot $\mathsf{G}_{\ell}$, we consider the set of nodes at distance exactly $\ell+1$ from $v$, which we denote by $\mathcal{N}_{\ell+1}(v)$. We introduce a global parameter $\rho\in(0,1]$ and add edges (with relation type $\ell$ as per equation 7) among $v$ and the fraction $\rho$ of nodes in $\mathcal{N}_{\ell+1}(v)$ with the lowest connectivity score – if this fraction is smaller than one, then we round it to one.
```

## Remarks

The source uses $\ell$ for the snapshot index and $L$ for the number of snapshots; this wiki reserves $L$ for the depth of a network and writes the snapshot index as $s$ and the number of snapshots as $T$. Here $G_s$ is the graph at snapshot $s$, with $G_0=G$. The snapshots are taken from the input graph $G$: the connectivity and locality measures are computed once on $G$, not recomputed after each rewiring (Section 4). With $\rho=0$ the layer update is that of a standard message-passing network on the input graph, and with $\rho=1$ it recovers the dense multi-relational $T$-hop network of the source.
