---
type: definition
kind: object
axis: data
summary: The input is the adjacency matrix as $N^2$ binary tokens, then $N^3$ padding tokens, then the source and target vertices in unary.
source: "[[merrill2025little]]"
locator: "Section 5 and its proof sketch"
review: draft
---

In the **padding-token adjacency-matrix encoding** of an $N$-vertex graph with adjacency matrix $A$, the input sequence consists of: $N^2$ binary tokens carrying the entries of $A$ in row-major order, followed by $N^3$ padding tokens, followed by the source vertex and then the target vertex of [[Graph connectivity task]], each written in unary with its own special token. The total input length is $N^2+N^3+u+v$, where $u$ and $v$ are the source and target vertex indices. The source writes the number of vertices as `n`; this note writes it $N$.

```quote
The input to the transformer is the adjacency matrix $A$ represented using $n^{2}$ tokens from $\{0,1\}$, followed by $n^{3}$ padding tokens $\square$, and finally the source and target nodes $s,t\in\{1,\ldots,n\}$ represented in unary notation using special tokens $a$ and $b$:
```

> [!notation]
> - $N$ — the number of vertices of the graph; the source writes it `n`.
> - $A$ — the adjacency matrix of the graph.
> - $u$ — the source vertex, written in unary after the padding tokens; the source writes it `s`.
> - $v$ — the target vertex, written in unary after the source; the source writes it `t`.

## Remarks

- The source uses the $N^3$ padding tokens as scratch space to hold ternary predicates while the $N^2$ adjacency tokens hold binary predicates (Section 5, proof sketch).
- This is not the node-adjacency tokenization of [[yehudai2025depth]]: there each of the $N$ tokens carries a whole adjacency row, whereas here each adjacency entry is its own token and extra padding tokens are added.
