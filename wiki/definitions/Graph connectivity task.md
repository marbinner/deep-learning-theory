---
type: definition
kind: object
axis: [data, target]
summary: The task of deciding whether a graph has a path from a given source vertex to a given target vertex.
source: "[[merrill2025little]]"
locator: "Section 5"
review: draft
---

The **graph connectivity task** (also called STCON or reachability) takes as input a graph $G$ together with a source vertex $u$ and a target vertex $v$, and asks whether there is a path in $G$ from $u$ to $v$. The target is the yes-or-no answer. The source writes the two vertices as `s` and `t`; this note writes them $u$ and $v$ because $t$ is training time in this wiki.

```quote
Let $G$ be a directed graph over $n$ vertices.
[...]
This value, as argued earlier, is $1$ if and only if $G$ has a path from $s$ to $t$.
```

> [!notation]
> - $G$ — the input graph.
> - $u$ — the source vertex; the source writes it `s`.
> - $v$ — the target vertex; the source writes it `t`.

## Remarks

- The source notes that the problem is complete for logspace Turing machines and can be expressed by log-depth threshold circuits (Section 5).
- The graph is encoded in the transformer input by [[Padding-token adjacency-matrix encoding]] in the source's construction.
