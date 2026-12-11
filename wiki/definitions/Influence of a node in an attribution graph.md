---
type: definition
kind: quantity
summary: The sum of the strengths of all paths from a node to the output logits of an attribution graph, computed from the absolute edge weights normalized at each node.
uses: ["[[Attribution graph]]"]
source: "[[Ameisen et al. 2025]]"
locator: "Attribution Graph Evaluation, Computing Node Influence"
review: draft
---

The **influence of a node in an attribution graph** is a score for how strongly the node reaches the output logits through every path, computed from the absolute edge weights of the graph normalized at each node. The strength of a path is the product of its edge weights after each weight is replaced by its absolute value and the incoming edges of each node are normalized to sum to one. With $M$ the normalized unsigned adjacency matrix of the graph, the indirect influence matrix is

$$C = M + M^2 + M^3 + \cdots = (I - M)^{-1} - I,$$

whose entry from a source node to a target node sums the strengths of every path between them. The influence of a node on the logits is the weighted average of the rows of $C$ that belong to the logit nodes, weighted by the probability that the model gives each logit.

```quote
Our graph-based metrics rely on quantities derived from the indirect influence matrix. Informally, this matrix measures how much each pair of nodes influences each other via all possible paths through the graph. [...] To construct this matrix, we start with the adjacency matrix of the graph. We replace all the edge weights with their absolute values (or simply clamp negative values to 0) to obtain an unsigned adjacency matrix and then normalize the input edges to each node so that they sum to 1. [...] The indirect influence matrix is B = A + A^2 + A^3 + \cdots, which is a Neumann series and can be efficiently computed as B = (I - A)^{-1} - I. [...] To compute a logit influence score for each node, we compute a weighted average of the rows of B corresponding to logit nodes (weighted by the probability of the particular logit).
```

> [!notation]
> - $M$ — the normalized unsigned adjacency matrix of an attribution graph.
> - $C$ — the indirect influence matrix of an attribution graph.

## Remarks

- The source writes `A` for the normalized unsigned adjacency matrix; this note writes $M$ so that $A_{s \to s'}$ stays the signed edge weight of the [[Attribution graph]].
- The source writes `B` for the indirect influence matrix; this note writes $C$ for it, for the same reason.
- The absolute value and the normalization are what make the sum a measure of the strength of a path rather than a signed attribution: an edge that suppresses a feature counts as much as one that excites it.
- The same quantity is used to prune a graph and to score a node, which is why the pruning of a graph counts the influence of the nodes it removes.
