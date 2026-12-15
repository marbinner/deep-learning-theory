---
type: definition
kind: object
axis: [data, target]
summary: The task of deciding whether a directed graph contains nodes $u$ and $v$ with edges in both directions between them.
source: "[[yehudai2025depth]]"
locator: "Section 4.2"
review: draft
---

The **two-cycle detection task** takes as input a directed graph and asks whether there are two nodes $u$ and $v$ such that both directed edges $(u,v)$ and $(v,u)$ exist. The target is the yes-or-no answer.

```quote
This section shows that for the problem of cycle detection, linear width is sufficient for solving the task with fixed-depth, and is also necessary.
We consider the 2-cycle detection problem for directed graphs. The task is to find nodes $u$ and $v$ such that the edges $(u,v)$ and $(v,u)$ exist.
```

> [!notation]
> - $u$, $v$ — nodes of the directed graph whose two opposite directed edges are sought.

## Remarks

- The source distinguishes this task from the one-versus-two-cycle problem of Section 4.1: the latter asks about the global cycle structure of a sparse graph, while two-cycle detection asks for a pair of opposite edges anywhere in a directed graph.
- The lower bound of the source for this task assumes the graph is embedded by adjacency rows ([[Node-adjacency tokenization]]) (Theorem 4.2).
