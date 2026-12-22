---
type: definition
kind: object
axis: [data, target]
summary: The task of continuing a depth-first search from its written record. The prompt lists the edges of a directed graph, the goal and the root, and the model outputs the next vertex, forward or back.
source: "[[ma2026transformers]]"
locator: "Section 2"
about: ["[[Chain-of-thought expressivity]]"]
review: draft
---

A directed graph has the vertices $1,\dots,N$, one of which is the root and one the goal. A **depth-first search** starts at the root and moves from vertex to vertex.

- **Forward.** If the current vertex has a child that has not been visited, move to such a child. A child of $u$ is a vertex $v$ with an edge $u\to v$.
- **Back.** Otherwise return to the vertex from which the current vertex was first reached, its **stack parent**.

The search ends when it reaches the goal, or when it is back at the root and no child of the root is left.

As a **token sequence**, the prompt lists the edges, each as its source, its target and a separator, and then the goal and the root. The model writes the moves of the search, one vertex per token. The task at each step is to give a correct next move. If several children are unvisited, each of them is correct.

```quote
If there exists an unvisited child $v$ with $(n\to v)\in{\mathcal{E}}$, the search moves to $v$, marks it as visited to avoid cycles, and continues recursively. If no unvisited child remains, the search backtracks to the parent of $n$ in the current search stack and explores alternative branches.
```

> [!notation]
> - $N$ — the number of vertices of the graph.
> - $u$ — the current vertex of the search.
> - $v$ — any vertex of the graph.

## Remarks

- The written record contains all steps, those into dead ends and those back as well. It is a chain of thought that shows the search and not only the final path. In [[Path-star graph path-finding]] the answer is the path alone.
- Each vertex has its own token, so a model is made for a fixed number of vertices.
