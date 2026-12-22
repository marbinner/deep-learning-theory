---
type: definition
kind: object
axis: data
summary: Training data that consist of one depth-first search on one small graph, a centre with D children and a short tail, with the names of the vertices permuted in all possible ways.
source: "[[ma2026transformers]]"
locator: "Section 4, Eqs. (11) to (13)"
uses: ["[[Depth-first search on a directed graph as a token sequence]]"]
review: draft
---

Take $N\ge7$ vertices and a number $D$ with $2\le D\le N-5$. The graph has a centre, vertex $1$, with an edge to each of its children $2,\dots,D+1$, and a tail $N-1\to N-2\to N-3\to1$ that leads to the centre. The root is $N-1$. The goal is $N$, which no edge reaches. All other vertices, if there are any, have no edges.

The [[Depth-first search on a directed graph as a token sequence|depth-first search]] walks down the tail, visits the children of the centre one after the other with a step back after each, and returns along the tail. The model is trained on $2D+2$ moves: the step from $N-3$ to the centre, the $2D$ steps to the children and back, and the step from the centre back to $N-3$.

The **training data** are all versions of this example that arise by permuting the names of the vertices, each with the same weight.

```quote
We train only on the $2K+2$ steps of $\tau_{0}$, which traverse all nodes reachable from $N-3$, visiting the children $2,\ldots,K+1$ of node $1$ in turn and backtracking after each
```

> [!notation]
> - $N$ — the number of vertices of the graph.
> - $D$ — the number of children of the centre of the training graph.

## Remarks

- The training loss asks for the child that comes next in the one recorded order. At the centre the model cannot know which of the unvisited children this is, so the training loss does not go to zero.
- The training moves never lead back to the root. Steps back to the root have to be learned from the other steps.
- The average over all relabellings makes the data symmetric in the vertices. This is what the analysis of training rests on.
