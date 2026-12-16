---
type: definition
kind: object
axis: [data, target]
summary: A task in which a model reads a cyclic permutation as an edge list and reports the node reached after a requested number of hops from a start node.
source: "[[sesodia2026inside]]"
locator: "Section 3.1"
review: draft
---

**Directed permutation traversal (dePo)** takes the edge list of a random single-cycle permutation $q$ on $N$ nodes, presented in shuffled order, a start node $s$ and a hop count $h$; the target is the node

$$q^h(s)$$

reached after $h$ hops along the cycle. Every intermediate hop has a known correct node $z_j=q^j(s)$, which the source uses to probe internal states without supervising them.

```quote
We focus on directed permutation traversal (dePo, Figure 2), a controlled depth-bound algorithmic task in the physics-of-LMs lineage (Allen-Zhu, 2025). A random permutation $\pi$ over $N=16$ nodes is sampled uniformly from the single $N$-cycles and presented to the model as an explicit edge list in shuffled order, followed by a query with a start node $s$ and a hop count $H$ whose answer is $\pi^{H}(s)$, the node $H$ steps along the cycle.
```

> [!notation]
> - $q$ — the cyclic permutation defining the graph; the source writes it `\pi`.
> - $N$ — the number of nodes in the cycle.
> - $s$ — the start node.
> - $h$ — the hop count; the source writes it `H`, which is the Hessian in the wiki.
> - $z_j$ — the intermediate reference node $q^j(s)$ after $j$ hops.

## Remarks

- The source uses $N=16$ in its main experiments and repeats the capability comparison at $N=32$ (Section 3.1); training and evaluation cover hop counts 1 to 15.
- The source presents multiple queries sharing an edge list and never supervises intermediate hops (Sections 3.1 and 3.3).
