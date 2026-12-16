---
type: definition
kind: object
summary: A chain of c nodes attached at one end to a clique of q nodes, the bottleneck graph of the lollipop example.
axis: data
source: "[[barbero2024locality]]"
locator: "Proposition 5.2 and its proof in Appendix A (Proposition A.2)"
review: draft
---

A **lollipop graph** is an undirected graph $G$ consisting of a chain of $c$ nodes attached at one end to a clique of $q$ nodes, with $q$ large enough for the statement that uses it; $v$ is the end node of the chain, $z$ is the node belonging to both the chain and the clique, and $u$ is a node in the interior of the clique.

> [!notation]
> - $G$ — the lollipop graph.
> - $c$ — the length of the chain; the source writes it $L$.
> - $q$ — the size of the clique; the source writes it $n$.
> - $v$ — the end node of the chain.
> - $z$ — the node where the chain meets the clique.
> - $u$ — a node in the interior of the clique.

```quote
Let $\mathsf{G}$ be a ‘lollipop’ graph composed of a chain of length $L$ attached to a clique of size $n$ sufficiently large. [...] Let us denote the end node of the chain by $v$, while $z$ is the node belonging to both the chain and the clique, and $u$ be any node in the interior of the clique.
```

## Remarks

The source writes the chain length as `L` and the clique size as `n`; this wiki reserves $L$ for the depth of a network and $n$ for the number of training examples, so this note writes them $c$ and $q$.
