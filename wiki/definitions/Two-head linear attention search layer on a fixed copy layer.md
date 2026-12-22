---
type: definition
kind: object
axis: architecture
summary: The second layer of a transformer for depth-first search. One head votes for unvisited children and one for the way back, both with linear attention, and only their four key-query matrices are trained.
source: "[[ma2026transformers]]"
locator: "Section 3.2, Eqs. (7) and (8); Section 4, Eq. (10)"
uses: ["[[Depth-first search on a directed graph as a token sequence]]"]
architectures: ["[[Transformers]]"]
review: draft
---

The model reads a [[Depth-first search on a directed graph as a token sequence|depth-first search written as tokens]] on a graph with $N$ vertices. Write $v_0,v_1,\dots,v_j$ for the vertices of the search so far, from the root $v_0$ to the current vertex $u=v_j$. The first layer is fixed. It copies to each token what the token before it holds, so every edge sits in one token as a pair of source and target, and every step $v_{i-1}\to v_i$ of the search sits in one token as well.

The second layer has two heads, with attention weights that are linear in the scores: there is no softmax. The value maps and the output map are fixed. Trained are four $N\times N$ matrices, whose entries are written with the row and the column in brackets. For each vertex $v$ the two heads compute

$$F_v=\sum_{\text{edges }s\to v}A_{\mathrm{edge}}(s,u)-\sum_{i\le j,\;v_i=v}A_{\mathrm{seen}}(v,u),\qquad
G_v=\sum_{1\le i\le j}\left(M_{\mathrm{arr}}(v_i,u)+M_{\mathrm{dep}}(v_{i-1},u)\right)\left(\mathbf 1\{v_{i-1}=v\}-\mathbf 1\{v_i=v\}\right)-M_{\mathrm{arr}}(v_0,u)\mathbf 1\{v_0=v\} .$$

The score of a vertex $v\ne u$ is $\max(F_v,0)+\max(G_v,0)$, and the score of the current vertex is set to $0$. The next move is drawn from the softmax over the $N$ vertices.

- The **forward head** $F$ votes for the ends of the edges that leave $u$ and against the vertices that have been visited.
- The **backtracking head** $G$ looks for the step by which the search first came to $u$, and votes for where that step came from.

```quote
We therefore fix ${\bm{W}}_{O},{\bm{W}}_{V}$ as in the construction and train the key-query matrices
```

> [!notation]
> - $N$ — the number of vertices of the graph.
> - $v_0,\dots,v_j$ — the vertices of the search so far, with the root $v_0$. $v$ without an index is any vertex.
> - $u$ — the current vertex of the search.
> - $s$ — the source of an edge.
> - $F_v$ — the output of the forward head for the vertex $v$.
> - $G_v$ — the output of the backtracking head for the vertex $v$.
> - $A_{\mathrm{edge}}$ — the trained matrix by which the current vertex attends to the sources of edges.
> - $A_{\mathrm{seen}}$ — the trained matrix by which it attends to visited vertices in the forward head.
> - $M_{\mathrm{arr}}$ — the trained matrix of the backtracking head for the end of a step of the search.
> - $M_{\mathrm{dep}}$ — the trained matrix of the backtracking head for the start of a step of the search.

## Remarks

- The source writes the four matrices as `A_2`, `A_1`, `B_1` and `B_2`, in the order of the list above. The formulas for $F_v$ and $G_v$ are the source's matrix products written out by this note.
- The roles of the heads are built in by the fixed value maps. One can only add the ends of edges, the other only the ends of steps. Training does not have to decide which head does what.
- Some weights carry out the search exactly: $A_{\mathrm{edge}}$ equal to the identity times a positive number, every entry of $A_{\mathrm{seen}}$ equal to that number, and $M_{\mathrm{arr}}$ and $M_{\mathrm{dep}}$ both equal to the identity times a smaller positive number (Theorem 3.6). The forward head then outvotes the other whenever a child is unvisited.
