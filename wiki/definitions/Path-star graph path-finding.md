---
type: definition
kind: object
summary: The task of finding the path from a start node to a goal node in a path-star graph, given the graph's adjacency list.
axis: [data, target]
source: "[[bachmann2024pitfalls]]"
locator: "Section 4.1"
about: ["[[Next-token prediction]]"]
review: draft
---

**Path-star graph path-finding** is the task of finding the path from a start node to a goal node in a path-star graph. A path-star graph $G$ is a directed graph with a central node $v_{\mathrm{start}}$ from which $D \ge 2$ paths of the same length $h \ge 2$ edges leave, exactly one of which ends at the node $v_{\mathrm{goal}}$. The nodes carry labels from $\{0, 1, \dots, N-1\}$, and the graph is presented to the model as its adjacency list, with each edge written so that the node farther from $v_{\mathrm{start}}$ comes second, followed by $v_{\mathrm{start}}$ and $v_{\mathrm{goal}}$. The answer is the sequence of nodes on the path from $v_{\mathrm{start}}$ to $v_{\mathrm{goal}}$, and an answer is correct when it matches that sequence token for token. Examples are drawn from a distribution $\mathcal{D}$ over such graphs, with the goal chosen at random among the ends of the $D$ paths and the order of the edges in the adjacency list shuffled.

```quote
Consider a path-finding problem on a directed graph $G$ with a set of nodes $\{{v}_{\tt{start}},{v}_{\tt{goal}},v_{1},v_{2},\ldots\}$. The graph is a “path-star” graph with ${v}_{\tt{start}}$ as the central node, with at least $2$ paths (each of length $l\geq 2$ edges) emanating from it, with a unique path ending in ${v}_{\tt{goal}}$. The task is to find a path from ${v}_{\tt{start}}$ to ${v}_{\tt{goal}}$. [...] we assume that the distribution $\mathcal{D}$ is over sequences where the prefix $\bm{p}$ represents a (randomly generated) graph, and the response represents the path from the start to the goal.
```

> [!notation]
> - $G$ — a path-star graph.
> - $v_{\mathrm{start}}$ — the central node of a path-star graph, from which every path leaves.
> - $v_{\mathrm{goal}}$ — the node at the end of the one path that the answer follows.
> - $D$ — the degree of the start node: the number of paths that leave it.
> - $h$ — the length of each path, in edges.
> - $N$ — the number of node labels.

## Remarks

- The source writes the graph as `G_{d,l}(N)`, with `d` the degree and `l` the path length; this note writes them $D$ and $h$, because $d$ is the input dimension and $l$ the layer index of this wiki.
- The paper fixes the topology across training and test and draws both from the same distribution, so a failure on the test graphs is a failure in distribution and not a failure to generalize to other sizes. The node labels differ between graphs and the adjacency list is shuffled, so a model that fits the training data has to compute something rather than look up a graph.
- The task is one with [[Lookahead task with sensitive leading tokens|sensitive leading tokens]]: the answer is the path, and its first node is the one that leads to the goal, so it depends on the rest of the path.
