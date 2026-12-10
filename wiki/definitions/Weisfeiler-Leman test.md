---
type: definition
kind: procedure
summary: An iterative test of graph isomorphism that refines a color on every node from the colors of its neighbors, run on both graphs in parallel.
source: "[[xu2018how]]"
locator: "Section 2"
review: draft
---

The **Weisfeiler-Leman test** of graph isomorphism starts from a color on every node and refines it in iterations: a node's new color is a hash of its own color together with the multiset of the colors of its neighbors. Run in parallel on two graphs, the test decides that they are not isomorphic if at some iteration the two graphs have different numbers of nodes with a given color. Its 1-dimensional form is also called naïve vertex refinement.

> [!notation]
> - $v$ — a node of the input graph.
> - $\kappa_l^{(t)}$ — the color of node $v$ after $t$ iterations of the test, written as a coloring of all nodes. The source writes the color of a node without its index and the iteration as a superscript.

```quote
The WL test iteratively (1) aggregates the labels of nodes and their neighborhoods, and (2) hashes the aggregated labels into unique new labels. The algorithm decides that two graphs are non-isomorphic if at some iteration the labels of the nodes between the two graphs differ.
```

## Remarks

The test is a heuristic: it distinguishes a broad class of graphs but not all non-isomorphic pairs; regular graphs are the standard example of a pair it can miss. A GNN that acts by [[Message-passing GNN|message passing]] computes something like a soft, learnable version of the same refinement, which is why the two are compared in expressive power throughout [[Expressivity of graph neural networks]].

The Morris et al. paper writes the update with the color of the previous iteration inside the hash as well: the code `c` is a hash of the pair of the node's own color and the multiset of its neighbors' colors, with a hash that maps injectively to unused colors, and the test terminates after at most as many iterations as the larger graph has nodes ([[morris2019weisfeiler]], Eq. (1)).
